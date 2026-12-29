//! The bridge between the typed `ModelAdmin<E, F>` and the type-erased
//! `AdminSite`: what a request can ask of a model without knowing `E`.
use sea_orm::{
    ColumnTrait, DbErr, IntoActiveModel, Iterable, PrimaryKeyToColumn,
    sea_query::{ColumnType, SelectStatement},
};
use serde_json::{Map, Value, json};

use super::{
    bulk_form::{BULK_ACTION, BULK_IDS, BulkForm},
    confirm_form::ConfirmForm,
    list::ListQuery,
    model_admin::{ListFilter, ListPage, ModelAdmin, OfferedAction},
};
use crate::{
    admin::constants::form_names,
    aliases::ADb,
    auth::{
        gate::{
            Delete, GateCtx, Guarded, Refusal, ResetPassword, Update,
            decision::{
                check::{authorize_create, authorize_list, authorize_row, authorize_view},
                refusal::RefusalReason,
                rights::{CrudAction, ReadableColumns},
            },
            write::bulk::{BulkChange, bulk_as},
        },
        model_meta::ModelMeta,
        user::current_user::CurrentUser,
    },
    component::Replacements,
    forms::{
        FormEntity, RuniqueForm,
        data::{read_key::read_key, save::row_param},
        form::Forms,
        traits::runique_form::FormAccess,
        validation_form::ValidationForm,
    },
    http::request::Request,
    schema::pk_type::Pk,
    translation::t,
    utils::{PkOf, has_several_keys, key_fields, key_in_row, key_values},
};

/// Column aliases of `count_query`.
pub(crate) const COUNT_RESOURCE: &str = "resource";
pub(crate) const COUNT_TOTAL: &str = "total";

/// Why an admin request couldn't be served.
#[derive(Debug)]
pub(crate) enum AdminError {
    /// The gate said no: the same answer whatever the reason.
    Refused(Refusal),
    /// The database failed: traced by the handler, never shown as is.
    Db(DbErr),
}

impl From<Refusal> for AdminError {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<DbErr> for AdminError {
    fn from(error: DbErr) -> Self {
        Self::Db(error)
    }
}

/// What `user` may see of one model's history: granted with the full read
/// right only (`read_own` alone can't tell whose a past row was).
pub(crate) struct HistoryScope {
    pub key: &'static str,
    pub title: String,
    /// The columns a diff may show.
    pub readable: ReadableColumns,
    /// Whether the label kept with each entry may be shown: it is a column's
    /// value, so it follows that column's read right.
    pub label_readable: bool,
}

/// What a grouped action came to.
pub(crate) enum BulkOutcome {
    Updated(u64),
    Deleted(u64),
    /// Nothing written: the gate's one message, or a malformed request.
    Refused(String),
}

/// What a form page (create, edit) shows next.
pub(crate) enum FormOutcome {
    /// The form to render: filled from the row, or as sent with its errors.
    Show(Value),
    /// Written: the page redirects. On the accounts' table, the email the
    /// form wrote, for the welcome link a created account gets.
    Saved(Option<String>),
}

/// A resource key or a column as a title: `doc_page` → `Doc page`.
pub(crate) fn readable(key: &str) -> String {
    let spaced = key.replace('_', " ");
    let mut chars = spaced.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => spaced,
    }
}

/// A value of a column of this type, as a row read as JSON holds it.
fn sample_value(column: &ColumnType) -> Value {
    match column {
        ColumnType::Boolean => json!(true),
        ColumnType::TinyInteger
        | ColumnType::SmallInteger
        | ColumnType::Integer
        | ColumnType::BigInteger
        | ColumnType::TinyUnsigned
        | ColumnType::SmallUnsigned
        | ColumnType::Unsigned
        | ColumnType::BigUnsigned
        | ColumnType::Year => json!(1),
        ColumnType::Float | ColumnType::Double => json!(1.5),
        ColumnType::Decimal(_) | ColumnType::Money(_) => json!("1.50"),
        ColumnType::DateTime | ColumnType::Timestamp => json!("2026-01-02T03:04:05"),
        ColumnType::TimestampWithTimeZone => json!("2026-01-02T03:04:05Z"),
        ColumnType::Date => json!("2026-01-02"),
        ColumnType::Time => json!("03:04:05"),
        ColumnType::Json | ColumnType::JsonBinary => json!({ "key": "value" }),
        ColumnType::Uuid => json!("00000000-0000-0000-0000-000000000001"),
        ColumnType::Array(_) => json!(["text"]),
        _ => json!("text"),
    }
}

/// What the site needs from a `ModelAdmin` without knowing `E`.
/// What the boot log says of a registered model.
pub(crate) struct BootSummary {
    /// Columns of the list.
    pub display: usize,
    pub filters: usize,
    /// Bulk actions declared on the list.
    pub actions: usize,
    /// Fields of the form; 0 when none is declared (every column is offered).
    pub form_fields: usize,
    /// Options set on the list that no page reads yet.
    pub without_effect: Vec<&'static str>,
}

#[async_trait::async_trait]
pub(crate) trait RegisteredModel: Send + Sync {
    fn key(&self) -> &'static str;
    /// The model as the boot log describes it.
    fn boot_summary(&self) -> BootSummary;

    /// The key of a list row, as text: what its links name it by.
    fn row_key(&self, row: &Value) -> Option<String>;

    fn check(&self) -> Result<(), String>;

    /// The name shown in the navigation: the builder's `title()`, else the
    /// model's plural (or singular) verbose name, else its key made readable.
    fn title(&self) -> String;

    /// The components replaced, and the blocks composed, on its pages only.
    fn components(&self) -> &Replacements;

    /// A row nobody wrote, a value in each column by its type; without
    /// `full`, none where the column allows it. For the rendering of the
    /// changed components when the application starts.
    fn sample_row(&self, full: bool) -> Value;

    /// The list with two such rows and everything it can offer; without `full`,
    /// no row, no filter, no action.
    fn sample_list(&self, full: bool) -> ListPage;

    /// Whether the navigation lists it for `user`: at least one right on it,
    /// as the gate resolves them. Listing opens nothing: each page still asks
    /// the gate.
    fn visible_to(&self, user: &CurrentUser) -> bool;

    /// Whether this model can stand in for the framework's accounts admin:
    /// the `eihwaz_users` table, with every protection of the base model.
    fn keeps_account_rules(&self) -> bool;

    /// `user`'s rights on this model, with its own key and framework flag:
    /// the one way to resolve them without knowing `E` .
    fn rights(&self, user: &CurrentUser) -> CrudAction;

    /// `SELECT '<key>' AS resource, COUNT(*) AS total` over the rows `user` may
    /// read, or `None` without the read right: the dashboard unites them into
    /// one query.
    fn count_query(&self, db: &ADb, user: &CurrentUser) -> Option<SelectStatement>;
    async fn list(
        &self,
        db: &ADb,
        user: &CurrentUser,
        query: &ListQuery,
        site_page_size: u64,
        site_filter_size: u64,
    ) -> Result<ListPage, AdminError>;
    /// What `user` may see of this model's history, or `None`.
    fn history_scope(&self, db: &ADb, user: &CurrentUser) -> Option<HistoryScope>;
    /// One row's page, `id` as it came in the URL.
    async fn detail(&self, db: &ADb, user: &CurrentUser, id: &str) -> Result<Value, AdminError>;
    /// The columns of a row's page, in the order it shows them.
    fn detail_order(&self) -> Vec<&'static str>;
    /// The label a page gives the column `name`: the one declared for its
    /// form, else its name with spaces and a capital (`Created at`).
    fn column_label(&self, name: &str) -> String;
    /// The columns holding HTML: the rich text fields of the admin's form.
    fn rich_columns(&self) -> Vec<String>;
    /// The create page: on GET the empty form, on POST the form sent,
    /// written through the gate as `user`.
    async fn create(&self, req: &Request, user: &CurrentUser) -> Result<FormOutcome, AdminError>;
    /// Whether this is the accounts' table: its rows have a password to reset.
    fn is_account_table(&self) -> bool;
    /// The columns an admin's grid offers on this model: never a secret nor
    /// the key, and on the accounts never a rank nor the activation, which
    /// have their own operations.
    fn grid_columns(&self) -> Vec<&'static str>;
    /// Whether `user` may send row `id`'s owner a reset link: the gate's
    /// `ResetPassword` on this account (the rank rule included) and the
    /// confirmation's CSRF token. `Some(account)` when granted.
    async fn reset_password(
        &self,
        req: &Request,
        user: &CurrentUser,
        id: &str,
    ) -> Result<Option<Pk>, AdminError>;
    /// A grouped action on the checked rows, sent by the list's bar: all of
    /// them or none, through the gate as `user`. At most a page of rows.
    async fn bulk(
        &self,
        req: &Request,
        user: &CurrentUser,
        site_page_size: u64,
    ) -> Result<BulkOutcome, AdminError>;
    /// Row `id`'s delete page: on GET the confirmation, on POST the delete
    /// through the gate as `user`.
    async fn delete(
        &self,
        req: &Request,
        user: &CurrentUser,
        id: &str,
    ) -> Result<FormOutcome, AdminError>;
    /// Row `id`'s edit page: on GET its form filled from the row, on POST the
    /// form sent, written through the gate as `user`.
    async fn edit(
        &self,
        req: &Request,
        user: &CurrentUser,
        id: &str,
    ) -> Result<FormOutcome, AdminError>;
}

#[async_trait::async_trait]
impl<E, F> RegisteredModel for ModelAdmin<E, F>
where
    E: ModelMeta,
    F: RuniqueForm + FormEntity<Entity = E>,
    E::ActiveModel: Send,
    E::Model: IntoActiveModel<E::ActiveModel>,
{
    fn key(&self) -> &'static str {
        E::KEY
    }

    fn boot_summary(&self) -> BootSummary {
        BootSummary {
            display: self.list.display_columns().len(),
            filters: self.list.filter_columns().len(),
            actions: self.list.actions.len(),
            form_fields: if self.form.is_empty() {
                0
            } else {
                self.form.read_columns().len()
            },
            without_effect: self.list.options_without_effect(),
        }
    }

    fn row_key(&self, row: &Value) -> Option<String> {
        key_in_row::<E>(row)
    }

    fn check(&self) -> Result<(), String> {
        self.validate()
    }

    fn rights(&self, user: &CurrentUser) -> CrudAction {
        CrudAction::resolve(user, E::KEY)
    }

    fn components(&self) -> &Replacements {
        &self.components
    }

    fn sample_row(&self, full: bool) -> Value {
        let schema = E::schema();
        let row: Map<String, Value> = E::Column::iter()
            .map(|col| {
                let name = col.json_key();
                let nullable = schema.columns.iter().any(|c| c.name == name && c.nullable);
                let value = if full || !nullable {
                    sample_value(col.def().get_column_type())
                } else {
                    Value::Null
                };
                (name.to_string(), value)
            })
            .collect();
        Value::Object(row)
    }

    fn sample_list(&self, full: bool) -> ListPage {
        let names = |columns: &[E::Column]| -> Vec<&'static str> {
            columns.iter().map(|c| c.json_key()).collect()
        };
        let mut columns = names(self.list.display_columns());
        // As the real list: a key of one column is in the links only.
        if !has_several_keys::<E>() {
            columns.retain(|name| !key_fields::<E>().any(|key| key == *name));
        }
        let mut page = ListPage {
            columns,
            sortable: names(self.list.sortable_columns()),
            rows: Vec::new(),
            total: 0,
            page: 1,
            page_size: 10,
            filters: Vec::new(),
            actions: Vec::new(),
        };
        if full {
            page.rows = vec![self.sample_row(true), self.sample_row(false)];
            page.total = 25;
            page.page = 2;
            page.filters = names(self.list.filter_columns())
                .into_iter()
                .map(|column| ListFilter {
                    column,
                    values: vec!["text".to_string()],
                    page: 1,
                    size: 1,
                    has_next: true,
                })
                .collect();
            page.actions = self
                .list
                .actions
                .iter()
                .enumerate()
                .map(|(index, action)| OfferedAction {
                    index,
                    label: action.label.clone(),
                })
                .collect();
        }
        page
    }

    fn title(&self) -> String {
        if let Some(title) = &self.title {
            return title.clone();
        }
        let schema = E::schema();
        schema
            .verbose_name_plural
            .or(schema.verbose_name)
            .unwrap_or_else(|| readable(E::KEY))
    }

    fn visible_to(&self, user: &CurrentUser) -> bool {
        let rights = self.rights(user);
        rights.can_create
            || rights.can_read
            || rights.can_read_own
            || rights.can_update
            || rights.can_update_own
            || rights.can_delete
            || rights.can_delete_own
    }

    fn keeps_account_rules(&self) -> bool {
        use sea_orm::EntityName;
        E::default().table_name() == crate::auth::user::Entity.table_name()
            && E::KEY == <crate::auth::user::Entity as ModelMeta>::KEY
            && E::IS_ACCOUNT_TABLE
            && E::IS_FRAMEWORK_TABLE
            && E::SECRET.iter().any(|c| c.json_key() == "password")
    }

    fn count_query(&self, db: &ADb, user: &CurrentUser) -> Option<SelectStatement> {
        use sea_orm::{
            QueryFilter, QuerySelect, QueryTrait,
            sea_query::{Asterisk, Expr, Func, SimpleExpr},
        };

        use crate::auth::gate::Guarded;
        let proof = authorize_list::<E>(&GateCtx { db, user }).ok()?;
        Some(
            E::find()
                .filter(proof.conditions())
                .select_only()
                .column_as(Expr::val(E::KEY), COUNT_RESOURCE)
                .column_as(
                    SimpleExpr::from(Func::count(Expr::col(Asterisk))),
                    COUNT_TOTAL,
                )
                .into_query(),
        )
    }

    async fn list(
        &self,
        db: &ADb,
        user: &CurrentUser,
        query: &ListQuery,
        site_page_size: u64,
        site_filter_size: u64,
    ) -> Result<ListPage, AdminError> {
        let proof = authorize_list::<E>(&GateCtx { db, user })?;
        let mut page = self
            .fetch_list(db, &proof, query, site_page_size, site_filter_size)
            .await?;
        // The bar offers a declared action only where the gate would let it
        // write: the update right, the column ticked, never the owner through
        // `_own` alone. It decides again on each row.
        let rights = user.rights_on(E::KEY);
        let crud = self.rights(user);
        if crud.can_update || crud.can_update_own {
            page.actions = self
                .list
                .actions
                .iter()
                .enumerate()
                .filter(|(_, a)| {
                    let name = a.col.json_key();
                    rights.columns.can_update(name)
                        && (crud.can_update || E::OWNER.is_none_or(|o| o.json_key() != name))
                })
                .map(|(index, a)| OfferedAction {
                    index,
                    label: a.label.clone(),
                })
                .collect();
        }
        Ok(page)
    }

    fn history_scope(&self, db: &ADb, user: &CurrentUser) -> Option<HistoryScope> {
        if !self.rights(user).can_read {
            return None;
        }
        let proof = authorize_list::<E>(&GateCtx { db, user }).ok()?;
        let readable = proof.readable().clone();
        let label_readable = E::LABEL.is_some_and(|c| readable.allows(c.json_key()));
        Some(HistoryScope {
            key: E::KEY,
            title: self.title(),
            readable,
            label_readable,
        })
    }

    async fn detail(&self, db: &ADb, user: &CurrentUser, id: &str) -> Result<Value, AdminError> {
        let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
        let id = read_key::<E>(id).ok_or_else(not_found)?;
        let proof = authorize_view::<E>(&GateCtx { db, user }, id)?;
        self.fetch_detail(db, &proof).await?.ok_or_else(not_found)
    }

    fn detail_order(&self) -> Vec<&'static str> {
        self.detail_columns().iter().map(|c| c.json_key()).collect()
    }

    fn column_label(&self, name: &str) -> String {
        self.form
            .label_of(name)
            .map_or_else(|| readable(name), str::to_string)
    }

    fn rich_columns(&self) -> Vec<String> {
        let mut form = Forms::new("");
        <F as FormAccess>::register_fields(&mut form);
        form.fields()
            .iter()
            .filter(|(_, field)| field.field_type() == "richtext")
            .map(|(name, _)| name.clone())
            .collect()
    }

    async fn create(&self, req: &Request, user: &CurrentUser) -> Result<FormOutcome, AdminError> {
        let db = &req.engine.db;
        authorize_create::<E>(&GateCtx { db, user })?;

        let mut form = req.form::<F>(form_names::CREATE);
        let forms = form.forms_mut();
        crate::auth::gate::write::change::type_fields::<E>(forms);
        self.shape_for_create(forms, &user.rights_on(E::KEY).columns);
        // A create points at no row: nothing in the URL may stand for a key.
        forms.path_params.clear();

        if req.method.is_safe() {
            return Ok(FormOutcome::Show(shown(forms)));
        }
        save_through_gate::<E, F>(form, req).await
    }

    fn is_account_table(&self) -> bool {
        E::IS_ACCOUNT_TABLE
    }

    fn grid_columns(&self) -> Vec<&'static str> {
        const ACCOUNT_RULES: [&str; 6] = [
            "is_superuser",
            "is_dirigeant",
            "is_admin",
            "is_active",
            "activated_at",
            "session_version",
        ];
        E::Column::iter()
            .map(|c| c.json_key())
            .filter(|name| !E::SECRET.iter().any(|s| s.json_key() == *name))
            // The key too when it is given with the row: creating one writes it.
            .filter(|name| {
                E::KEY_IS_GIVEN
                    || !E::PrimaryKey::iter().any(|k| k.into_column().json_key() == *name)
            })
            .filter(|name| !(E::IS_ACCOUNT_TABLE && ACCOUNT_RULES.contains(name)))
            // The list fields have no column: a right reaches them by their
            // name, so the grid offers them after the columns.
            .chain(E::LISTS.iter().copied())
            .collect()
    }

    async fn reset_password(
        &self,
        req: &Request,
        user: &CurrentUser,
        id: &str,
    ) -> Result<Option<Pk>, AdminError> {
        let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
        if !E::IS_ACCOUNT_TABLE {
            return Err(not_found());
        }
        let key = read_key::<E>(id).ok_or_else(not_found)?;
        let proof = authorize_row::<ResetPassword, E>(
            &GateCtx {
                db: &req.engine.db,
                user,
            },
            key.clone(),
        )
        .await?;
        let form = req.form::<ConfirmForm<E>>(form_names::RESET_PASSWORD);
        if ValidationForm::try_form(form, req).await.is_err() {
            return Ok(None);
        }
        use sea_orm::QueryFilter;
        // The rank rule is in the proof's conditions, not checked beforehand:
        // the account is read under them, one above the user's rank reads as missing.
        let target = E::find_by_id(key)
            .filter(proof.conditions())
            .one(&*req.engine.db)
            .await
            .map_err(AdminError::Db)?;
        if target.is_none() {
            return Err(not_found());
        }
        // The accounts' table keys its rows by `Pk`: the same text reads as one.
        id.parse::<Pk>().map(Some).map_err(|_| not_found())
    }

    async fn bulk(
        &self,
        req: &Request,
        user: &CurrentUser,
        site_page_size: u64,
    ) -> Result<BulkOutcome, AdminError> {
        let refused = || BulkOutcome::Refused(Refusal::new(RefusalReason::NoRight).message());
        let form = req.form::<BulkForm<E>>(form_names::BULK);
        let Ok(form) = ValidationForm::try_form(form, req).await else {
            return Ok(refused());
        };
        let value = |name: &str| {
            form.forms()
                .fields()
                .get(name)
                .map(|f| f.value().to_string())
                .unwrap_or_default()
        };
        // Every key must read as the model's: one that doesn't is refused,
        // never skipped. No more rows than a page shows.
        let ids: Option<Vec<PkOf<E>>> = value(BULK_IDS)
            .split(',')
            .filter(|id| !id.trim().is_empty())
            .map(|id| read_key::<E>(id.trim()))
            .collect();
        let Some(ids) = ids else {
            return Ok(refused());
        };
        if ids.is_empty() {
            return Ok(BulkOutcome::Refused(
                t(runique_i18n::keys::admin::bulk::error::NO_SELECTION).into_owned(),
            ));
        }
        if ids.len() as u64 > self.list.default_page_size(site_page_size) {
            return Ok(refused());
        }
        let action = value(BULK_ACTION);
        let change = if action == "delete" {
            BulkChange::Delete
        } else {
            let Some(declared) = action
                .strip_prefix('a')
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|n| self.list.actions.get(n))
            else {
                return Ok(refused());
            };
            BulkChange::Set(declared.col, declared.value.clone())
        };
        let level = crate::log::log_level!(admin.bulk);
        match bulk_as::<E>(user, &ids, &change, &req.engine.db).await {
            Ok(count) => {
                if let Some(level) = level {
                    crate::runique_log!(level, resource = E::KEY, action = %action, rows = count, "{}", t(runique_i18n::keys::admin::log::BULK_DONE));
                }
                Ok(match change {
                    BulkChange::Delete => BulkOutcome::Deleted(count),
                    BulkChange::Set(..) => BulkOutcome::Updated(count),
                })
            }
            Err(sea_orm::DbErr::Custom(message)) => {
                if let Some(level) = level {
                    crate::runique_log!(level, resource = E::KEY, action = %action, "{}", t(runique_i18n::keys::admin::log::BULK_REFUSED));
                }
                Ok(BulkOutcome::Refused(message))
            }
            Err(e) => Err(AdminError::Db(e)),
        }
    }

    async fn delete(
        &self,
        req: &Request,
        user: &CurrentUser,
        id: &str,
    ) -> Result<FormOutcome, AdminError> {
        let db = &req.engine.db;
        let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
        let key = read_key::<E>(id).ok_or_else(not_found)?;
        let gate = GateCtx { db, user };
        // Without the delete right on this row, not even the confirmation.
        authorize_row::<Delete, E>(&gate, key.clone()).await?;

        let mut form = req.form::<ConfirmForm<E>>(form_names::DELETE);
        let forms = form.forms_mut();
        name_row::<E>(forms, form_names::DELETE, id).ok_or_else(not_found)?;

        if req.method.is_safe() {
            // A confirmation names a row that exists: a rank that needs no
            // row to be allowed still gets none for a missing one.
            let view = authorize_view::<E>(&gate, key)?;
            self.fetch_detail(db, &view).await?.ok_or_else(not_found)?;
            return Ok(FormOutcome::Show(shown(forms)));
        }
        match ValidationForm::try_form(form, req).await {
            Ok(valid) => match valid.delete(db).await {
                Ok(_) => {
                    log_crud(E::KEY, runique_i18n::keys::admin::log::OUTCOME_DELETED);
                    Ok(FormOutcome::Saved(None))
                }
                Err(form) => {
                    log_crud(
                        E::KEY,
                        runique_i18n::keys::admin::log::OUTCOME_DELETE_REFUSED,
                    );
                    Ok(FormOutcome::Show(shown(form.forms())))
                }
            },
            Err(form) => Ok(FormOutcome::Show(shown(form.forms()))),
        }
    }

    async fn edit(
        &self,
        req: &Request,
        user: &CurrentUser,
        id: &str,
    ) -> Result<FormOutcome, AdminError> {
        let db = &req.engine.db;
        let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
        let key = read_key::<E>(id).ok_or_else(not_found)?;
        let gate = GateCtx { db, user };
        // The page leads to an update: without that right on this row, it
        // shows nothing either.
        authorize_row::<Update, E>(&gate, key.clone()).await?;
        let view = authorize_view::<E>(&gate, key.clone())?;
        let readable = view.readable().preserve::<E>(&self.form_columns());
        // The list fields this account may read, by name: they have no column.
        let lists: Vec<&'static str> = E::LISTS
            .iter()
            .copied()
            .filter(|name| view.readable().allows(name))
            .collect();

        let mut form = req.form::<F>(form_names::UPDATE);
        let forms = form.forms_mut();
        crate::auth::gate::write::change::type_fields::<E>(forms);
        self.shape_for_edit(forms, &readable, &lists, &user.rights_on(E::KEY).columns);
        // `save_as` looks for the row under the form's name and the key's; the
        // route calls it `{id}` whatever the model names it.
        name_row::<E>(forms, form_names::UPDATE, id).ok_or_else(not_found)?;
        // A form with a field for the key shows this row's, locked: it never
        // changes, and the request has no say in it.
        for field in key_fields::<E>() {
            forms.given_key(field);
        }
        forms.lock_given_key();

        if req.method.is_safe() {
            let mut row = self.fetch_detail(db, &view).await?.ok_or_else(not_found)?;
            // The row is read above under the proof's conditions; its lists
            // follow, only those the gate lets this account read.
            if !lists.is_empty()
                && let Some(read) = row.as_object_mut()
            {
                for (name, values) in E::list_values(key, &**db).await? {
                    if lists.contains(&name) {
                        read.insert(name.to_string(), Value::String(values));
                    }
                }
            }
            forms.fill_from_model(&row);
            return Ok(FormOutcome::Show(shown(forms)));
        }
        save_through_gate::<E, F>(form, req).await
    }
}

/// The form as the template reads it: its HTML, errors and fields.
/// One line per write through the admin's forms, on the `admin.crud` channel.
/// The detail of the change is in the history; a refusal's reason is logged by
/// the gate.
fn log_crud(resource: &'static str, outcome: &'static str) {
    if let Some(level) = crate::log::log_level!(admin.crud) {
        crate::runique_log!(
            level,
            resource,
            outcome = %t(outcome),
            "{}",
            t(runique_i18n::keys::admin::log::WRITE)
        );
    }
}

/// Gives the form called `name` the address of the row `id`, as if its route
/// named each column of the key. `None` when `id` is no key of `E`.
fn name_row<E: ModelMeta>(form: &mut Forms, name: &str, id: &str) -> Option<()> {
    for (field, value) in key_values::<E>(id)? {
        form.path_params.insert(row_param(name, field), value);
    }
    Some(())
}

fn shown(form: &Forms) -> Value {
    serde_json::to_value(form).unwrap_or_default()
}

/// Validates the form sent, then saves it: under the admin's constraint,
/// `save` writes through the gate. `Saved`, or the form back with its errors.
async fn save_through_gate<E, F>(form: F, req: &Request) -> Result<FormOutcome, AdminError>
where
    E: ModelMeta,
    F: RuniqueForm + FormEntity<Entity = E>,
    E::ActiveModel: Send,
    E::Model: IntoActiveModel<E::ActiveModel>,
{
    match ValidationForm::try_form(form, req).await {
        Ok(form) => match form.save(&req.engine.db).await {
            Ok(form) => {
                log_crud(E::KEY, runique_i18n::keys::admin::log::OUTCOME_SAVED);
                Ok(FormOutcome::Saved(E::IS_ACCOUNT_TABLE.then(|| {
                    form.forms()
                        .fields()
                        .get("email")
                        .map(|f| f.value().trim().to_string())
                        .unwrap_or_default()
                })))
            }
            Err(form) => {
                log_crud(E::KEY, runique_i18n::keys::admin::log::OUTCOME_SAVE_REFUSED);
                Ok(FormOutcome::Show(shown(form.forms())))
            }
        },
        Err(form) => Ok(FormOutcome::Show(shown(form.forms()))),
    }
}

#[cfg(feature = "sqlite")]
#[cfg(test)]
#[path = "tests/registered.rs"]
mod tests;
