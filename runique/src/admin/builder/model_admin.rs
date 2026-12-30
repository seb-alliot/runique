//! One model's admin: one block per responsibility, each set through a closure.
use std::marker::PhantomData;

use futures_util::future::try_join_all;
use runique_i18n::keys::framework::build::error;
use sea_orm::{
    ColumnTrait, Condition, DbErr, FromQueryResult, Iterable, PaginatorTrait, PrimaryKeyToColumn,
    QueryFilter, QueryResult, QuerySelect,
};
use serde_json::Value;

use super::{
    form::FormConfig,
    list::{ListConfig, ListQuery, ROW_OWNER, TOTAL},
};
use crate::{
    aliases::ADb,
    auth::{
        constants::RANK_FLAGS,
        gate::{Authorized, Guarded, List, View},
        model_meta::ModelMeta,
        permissions::rights::ColumnRights,
    },
    component::{BlockEntry, BlockKey, ComponentKey, Part, Replacements},
    db::sql_dialect::page_offset,
    forms::{FormEntity, RuniqueForm, constants::FORM_NAME_KEY, form::Forms},
    schema::{ColumnDef, ModelSchema, pk_type::Pk},
    security::csrf::CSRF_TOKEN_KEY,
    translation::tf,
    utils::{by_field_name, has_several_keys, key_fields, with_primary_key},
};

/// `columns` with those holding a date or a time last, each group in its order.
fn time_columns_last<C: ColumnTrait>(columns: impl IntoIterator<Item = C>) -> Vec<C> {
    use sea_orm::sea_query::ColumnType;

    let (time, mut others): (Vec<C>, Vec<C>) = columns.into_iter().partition(|col| {
        matches!(
            col.def().get_column_type(),
            ColumnType::Date
                | ColumnType::Time
                | ColumnType::DateTime
                | ColumnType::Timestamp
                | ColumnType::TimestampWithTimeZone
        )
    });
    others.extend(time);
    others
}

/// The page `page` of `size` values, and one more when there is a next page:
/// what `ListConfig::filter_values` reads from the rows.
fn one_page(values: &[String], page: u64, size: u64) -> Vec<String> {
    let count = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
    values
        .iter()
        .skip(count(page_offset(page, size)))
        .take(count(size.saturating_add(1)))
        .cloned()
        .collect()
}

#[doc = include_str!("../../../doc-tests/admin/model_admin.md")]
pub struct ModelAdmin<E: ModelMeta, F = <E as ModelMeta>::Form> {
    pub list: ListConfig<E>,
    pub form: FormConfig<E>,
    /// The model's name in the admin, when set with `title()`.
    pub(super) title: Option<String>,
    /// The components replaced, and the blocks composed, on its pages only.
    pub(super) components: Replacements,
    /// `F` was given to `with_form`: its fields are held to the model at boot.
    pub(super) custom_form: bool,
    /// The form the create and edit pages build: `F`.
    pub(super) form_type: PhantomData<fn() -> F>,
}

/// One filter of a list: its column and the page of values it offers.
#[derive(serde::Serialize)]
pub(crate) struct ListFilter {
    pub column: &'static str,
    pub values: Vec<String>,
    /// The page of values shown, from 1.
    pub page: u64,
    /// Values per page of this group.
    pub size: u64,
    /// Whether values follow this page.
    pub has_next: bool,
}

/// A declared action the list's bar offers this account.
#[derive(serde::Serialize, Clone)]
pub struct OfferedAction {
    /// Its rank among the declared actions, what the bar sends (`a<n>`).
    pub index: usize,
    pub label: String,
}

/// One page of a list, ready for the template.
#[derive(serde::Serialize)]
pub(crate) struct ListPage {
    /// The columns shown, key out: the headers, cut tike the query.
    pub columns: Vec<&'static str>,
    /// The readable columns the list sorts on, in their declared order.
    pub sortable: Vec<&'static str>,
    pub rows: Vec<Value>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
    /// The readable filtered columns, with their values in the proof's scope.
    pub filters: Vec<ListFilter>,
    /// The declared actions this account may run.
    pub actions: Vec<OfferedAction>,
}

/// One row of the list query: the columns shown, plus the window total read
/// as a typed integer (SQLite gives a computed column no type, so the JSON
/// conversion alone would drop it).
struct ListRow {
    fields: Value,
    total: i64,
    /// Its owner, when the list asks for it.
    owner: Option<Pk>,
}

impl FromQueryResult for ListRow {
    fn from_query_result(res: &QueryResult, pre: &str) -> Result<Self, DbErr> {
        Ok(Self {
            fields: Value::from_query_result(res, pre)?,
            total: res.try_get(pre, TOTAL)?,
            // Not asked, or not read: nobody's row, which shows the least.
            owner: res.try_get(pre, ROW_OWNER).ok(),
        })
    }
}

impl<E: ModelMeta> Default for ModelAdmin<E> {
    fn default() -> Self {
        Self {
            list: ListConfig::default(),
            form: FormConfig::default(),
            title: None,
            components: Replacements::default(),
            custom_form: false,
            form_type: PhantomData,
        }
    }
}

impl<E: ModelMeta> ModelAdmin<E> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<E, F> ModelAdmin<E, F>
where
    E: ModelMeta,
    F: RuniqueForm + FormEntity<Entity = E>,
{
    /// Builds the create and edit pages from `G`, a form of this model
    /// declared in the project (`#[form(schema = …)]`), instead of the
    /// model's own: its `customize` and its `clean` then apply in the admin
    /// too. `G` is held to the model when the application starts: every
    /// field a column or a list field of the model, none secret, none
    /// missing to create a row. What an account may read and write stays the
    /// gate's decision: the form can only narrow it.
    pub fn with_form<G>(self) -> ModelAdmin<E, G>
    where
        G: RuniqueForm + FormEntity<Entity = E>,
    {
        ModelAdmin {
            list: self.list,
            form: self.form,
            title: self.title,
            components: self.components,
            custom_form: true,
            form_type: PhantomData,
        }
    }

    /// A list that declares no `display` shows every column but the secret
    /// ones; on the accounts, only the name, email and state. An account's
    /// other columns (rank, activation date) are never listed by default.
    pub(crate) fn with_default_display(mut self) -> Self {
        use sea_orm::Iterable;
        if self.list.has_display() {
            return self;
        }
        let shown = E::Column::iter().filter(|c| {
            let name = c.json_key();
            if E::IS_ACCOUNT_TABLE {
                ["username", "email", "is_active"].contains(&name)
            } else {
                !E::SECRET.iter().any(|s| s.json_key() == name)
            }
        });
        self.list = self.list.display(time_columns_last(shown));
        self
    }

    /// The model's name in the navigation and on its pages. Without it: the
    /// model's `verbose_name_plural`, `verbose_name`, else its table name.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Replaces a component of Runique, or the frame of a block, on this
    /// model's pages only, over what the builder's `with_component` says for
    /// every model. The start is refused if none of its pages shows it.
    ///
    /// ```rust,ignore
    /// .with_component(admin::Component::ListCard, include_str!("../components/note_card.html"))
    /// ```
    pub fn with_component(mut self, key: impl ComponentKey, content: &str) -> Self {
        self.components.add(key.component(), content);
        self
    }

    /// Changes the components a block is made of, on this model's pages only:
    /// the builder's `with_block`, for one model.
    pub fn with_block(mut self, key: impl BlockKey, parts: Vec<Part>) -> Self {
        self.components.compose(BlockEntry::of(key), parts);
        self
    }

    pub fn list(mut self, l: impl FnOnce(ListConfig<E>) -> ListConfig<E>) -> Self {
        self.list = l(self.list);
        self
    }

    pub fn form(mut self, f: impl FnOnce(FormConfig<E>) -> FormConfig<E>) -> Self {
        self.form = f(self.form);
        self
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        let mut errors = Vec::new();
        errors.extend(self.list.validate().err());
        errors.extend(self.form.validate().err());
        if E::IS_ACCOUNT_TABLE {
            self.check_account_flags(&mut errors);
        }
        self.check_secrets(&mut errors);
        self.check_actions(&mut errors);

        let mut model_form = Forms::new("");
        <F as crate::forms::FormAccess>::register_fields(&mut model_form);
        self.check_declared_fields(&model_form, &mut errors);
        // A form of the project is held to the model: the model's own is
        // generated from it, this one is written by hand.
        if self.custom_form {
            Self::check_custom_fields(&model_form, &mut errors);
            Self::check_custom_form_fills(&model_form, &mut errors);
        }
        if !self.form.is_empty() {
            self.check_create_fills(&mut errors);
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(tf(
                error::ADMIN_MODEL_INVALID,
                &[E::KEY.to_string(), errors.join("\n")],
            ))
        }
    }

    /// Neither a grouped action nor a listed field changes a rank flag.
    fn check_account_flags(&self, errors: &mut Vec<String>) {
        // A rank and the activation have their own rules (the rank rule,
        // `activated_at`): never a grouped action.
        for name in RANK_FLAGS.iter().chain(["is_active"].iter()) {
            if self.list.actions.iter().any(|a| a.col.json_key() == *name) {
                errors.push(tf(error::ADMIN_ACTION_OWN_RULES, &[name]));
            }
        }
        for flag in RANK_FLAGS {
            if self.form.has_field(flag) {
                errors.push(tf(error::ADMIN_RANK_FLAG_IN_FIELDS, &[flag]));
            }
        }
    }

    /// No list of columns names a secret one.
    fn check_secrets(&self, errors: &mut Vec<String>) {
        for secret in E::SECRET {
            let name = secret.json_key();
            for list in self
                .list
                .lists_using(name)
                .into_iter()
                .chain(self.form.lists_using(name))
            {
                errors.push(tf(
                    error::ADMIN_SECRET_COLUMN_IN_LIST,
                    &[list.to_string(), name.to_string()],
                ));
            }
        }
    }

    /// A grouped action changes a column the edit form can write.
    fn check_actions(&self, errors: &mut Vec<String>) {
        // Without `.form()`, every field of the model's form is written: the
        // action only has to stay off what `.form()` would freeze.
        for action in &self.list.actions {
            let name = action.col.json_key();
            if !self.form.is_empty() && !self.form.writable_on_edit(name) {
                errors.push(tf(
                    error::ADMIN_ACTION_NOT_WRITTEN_ON_EDIT,
                    &[action.label.to_string(), name.to_string()],
                ));
            }
            if E::OWNER.is_some_and(|owner| owner.json_key() == name) {
                errors.push(tf(
                    error::ADMIN_ACTION_ON_OWNER,
                    &[action.label.to_string(), name.to_string()],
                ));
            }
        }
    }

    /// Each declared column needs its field in the admin's form (the
    /// model's, or the one given to `with_form`), one that can hold the
    /// column's type: checked once here, not on every write.
    fn check_declared_fields(&self, model_form: &Forms, errors: &mut Vec<String>) {
        for col in self.form.field_columns() {
            let name = col.json_key();
            match model_form.fields().get(name) {
                None if self.custom_form => {
                    errors.push(tf(error::ADMIN_FIELD_NOT_IN_CUSTOM_FORM, &[name]))
                }
                None => errors.push(tf(error::ADMIN_FIELD_NOT_IN_MODEL_FORM, &[name])),
                Some(field) if !field.accepts_column(col.def().get_column_type()) => {
                    errors.push(tf(error::ADMIN_FIELD_CANNOT_HOLD_TYPE, &[name]));
                }
                Some(_) => {}
            }
        }
    }

    /// The fields of a form given to `with_form` are columns it may write.
    fn check_custom_fields(model_form: &Forms, errors: &mut Vec<String>) {
        for (name, field) in model_form.fields() {
            let name = name.as_str();
            if name == CSRF_TOKEN_KEY || name == FORM_NAME_KEY {
                continue;
            }
            let Some(col) = E::Column::iter().find(|c| c.json_key() == name) else {
                if !E::LISTS.contains(&name) {
                    errors.push(tf(error::ADMIN_WITH_FORM_UNKNOWN, &[name]));
                }
                continue;
            };
            if E::SECRET.iter().any(|s| s.json_key() == name) {
                errors.push(tf(error::ADMIN_WITH_FORM_SECRET, &[name]));
            } else if E::IS_ACCOUNT_TABLE && RANK_FLAGS.contains(&name) {
                errors.push(tf(error::ADMIN_WITH_FORM_RANK_FLAG, &[name]));
            } else if !field.accepts_column(col.def().get_column_type()) {
                errors.push(tf(error::ADMIN_WITH_FORM_CANNOT_HOLD_TYPE, &[name]));
            }
        }
    }

    /// What a create can't do without, a form given to `with_form` asks for.
    fn check_custom_form_fills(model_form: &Forms, errors: &mut Vec<String>) {
        for col in E::schema().columns_to_fill() {
            let name = col.name.as_str();
            // A secret column is never the form's to fill.
            let secret = E::SECRET.iter().any(|s| s.json_key() == name);
            if !secret && !Self::filled_elsewhere(&col) && !model_form.fields().contains_key(name) {
                errors.push(tf(error::ADMIN_WITH_FORM_MISSING_REQUIRED, &[name]));
            }
        }
    }

    /// What a create can't do without, `.form()` asks for.
    fn check_create_fills(&self, errors: &mut Vec<String>) {
        for col in E::schema().columns_to_fill() {
            let name = col.name.as_str();
            if Self::filled_elsewhere(&col) || self.form.writable_on_create(name) {
                continue;
            }
            if E::SECRET.iter().any(|s| s.json_key() == name) {
                errors.push(tf(error::ADMIN_SECRET_REQUIRED, &[name]));
            } else if self.form.has_field(name) {
                // Listed, but `readonly` takes it out of the create form too.
                errors.push(tf(error::ADMIN_REQUIRED_READONLY, &[name]));
            } else {
                errors.push(tf(error::ADMIN_REQUIRED_MISSING, &[name]))
            };
        }
    }

    /// Whether a create gets the value of `col` without its form.
    fn filled_elsewhere(col: &ColumnDef) -> bool {
        let name = col.name.as_str();
        col.nullable
            || col.default.is_some()
            || col.auto_now
            || col.auto_now_update
            || col.ignored
            || (E::IS_ACCOUNT_TABLE && name == "password")
            // The gate sets it to the account creating the row.
            || E::OWNER.is_some_and(|owner| owner.json_key() == name)
    }

    /// One page of the list. Taking the gate's proof, it can't run without
    /// it: the proof's scope narrows every row and the total.
    pub(crate) async fn fetch_list(
        &self,
        db: &ADb,
        proof: &Authorized<List, E>,
        query: &ListQuery,
        site_page_size: u64,
        site_filter_size: u64,
    ) -> Result<ListPage, DbErr> {
        let backend = db.get_database_backend();
        let list = self.list.for_viewer(proof);
        let page_size = list.page_size(query, site_page_size);
        let page = query.page.max(1);
        let rows: Vec<ListRow> = list
            .select(backend, proof.conditions(), query)
            .limit(page_size)
            .offset(page_offset(page, page_size))
            .into_model::<ListRow>()
            .all(&**db)
            .await?;

        let total = match rows.first() {
            Some(row) => u64::try_from(row.total).unwrap_or(0),
            None if page > 1 => {
                list.filtered(backend, proof.conditions(), query)
                    .count(&**db)
                    .await?
            }
            None => 0,
        };

        let rows = rows
            .into_iter()
            .map(|mut row| {
                if let Some(fields) = row.fields.as_object_mut() {
                    fields.remove(TOTAL);
                    fields.remove(ROW_OWNER);
                }
                let mut fields = by_field_name::<E>(row.fields);
                list.hide_from_others(&mut fields, row.owner.as_ref());
                fields
            })
            .collect();

        // The key is what the row's links are for. One of several columns is
        // data of the row, shown like the others.
        let keys: Vec<&str> = match has_several_keys::<E>() {
            true => Vec::new(),
            false => key_fields::<E>().collect(),
        };

        let columns = list
            .display_columns()
            .iter()
            .map(|c| c.json_key())
            .filter(|name| !keys.contains(name))
            .collect();
        let sortable = list
            .sortable_columns()
            .iter()
            .map(|c| c.json_key())
            .collect();
        let size = list.filter_page_size(query, site_filter_size);
        let schema = E::schema();
        let filters = try_join_all(list.filter_columns().iter().map(|col| {
            let scope = proof.conditions().add(list.rows_showing(col));
            Self::filter_group(db, scope, query, schema, *col, size)
        }))
        .await?;
        Ok(ListPage {
            columns,
            sortable,
            rows,
            total,
            page,
            page_size,
            filters,
            actions: Vec::new(),
        })
    }

    /// One filter group of the list: the values the model declares for `col`,
    /// or without any those of the rows in `scope`, `size` a page.
    async fn filter_group(
        db: &ADb,
        scope: Condition,
        query: &ListQuery,
        schema: &ModelSchema,
        col: E::Column,
        size: u64,
    ) -> Result<ListFilter, DbErr> {
        let backend = db.get_database_backend();
        let declared = ListConfig::<E>::declared_values(backend, schema, col);
        let fetch = async |page: u64| match &declared {
            Some(values) => Ok(one_page(values, page, size)),
            None => {
                ListConfig::<E>::filter_values(backend, scope.clone(), col, page, size)
                    .into_tuple::<String>()
                    .all(&**db)
                    .await
            }
        };
        let mut page = query.filter_page(col.json_key());
        let mut values = fetch(page).await?;
        // A page past the last (an old link, values gone since): the
        // first page instead of an empty group with no way back.
        if values.is_empty() && page > 1 {
            page = 1;
            values = fetch(1).await?;
        }
        let has_next = values.len() as u64 > size;
        values.truncate(usize::try_from(size).unwrap_or(usize::MAX));
        Ok(ListFilter {
            column: col.json_key(),
            values,
            page,
            size,
            has_next,
        })
    }

    /// One row's page: the form's columns, read in one query filtered by the
    /// proof's scope. `None` when no row matches, whether it is missing or out
    /// of the user's reach: the caller refuses both alike.
    pub(crate) async fn fetch_detail(
        &self,
        db: &ADb,
        proof: &Authorized<View, E>,
    ) -> Result<Option<Value>, DbErr> {
        let Some(id) = proof.id() else {
            return Ok(None);
        };
        let columns = proof.readable().preserve::<E>(&self.detail_columns());
        // The key is always read: a row none of whose columns is shown here
        // still exists. What this account may not read of it goes no further.
        let unread: Vec<&str> = key_fields::<E>()
            .filter(|name| has_several_keys::<E>() && !proof.readable().allows(name))
            .collect();
        let row = E::find_by_id(id.clone())
            .filter(proof.conditions())
            .select_only()
            .columns(with_primary_key::<E>(columns))
            .into_json()
            .one(&**db)
            .await?;
        Ok(row.map(by_field_name::<E>).map(|mut row| {
            if let Some(fields) = row.as_object_mut() {
                fields.retain(|name, _| !unread.contains(&name.as_str()));
            }
            row
        }))
    }
}

impl<E, F> ModelAdmin<E, F>
where
    E: ModelMeta,
    F: RuniqueForm + FormEntity<Entity = E>,
{
    /// The row's page shows what the list shows, in its order, then what else
    /// the form holds, dates and times last; the key comes with the form's columns.
    pub(crate) fn detail_columns(&self) -> Vec<E::Column> {
        let mut columns: Vec<E::Column> = self.list.display_columns().to_vec();
        for col in self.form_columns() {
            if !columns.iter().any(|c| c.json_key() == col.json_key()) {
                columns.push(col);
            }
        }
        time_columns_last(columns)
    }

    /// The columns the form pages work on: the declared fields, or without
    /// `.form()` every column but the secret ones. The key comes with them.
    pub(crate) fn form_columns(&self) -> Vec<E::Column> {
        if !self.form.is_empty() {
            return self.form.read_columns();
        }
        E::Column::iter()
            .filter(|c| !E::SECRET.iter().any(|s| s.json_key() == c.json_key()))
            // Bumped by the framework to revoke sessions: nothing to read or edit.
            .filter(|c| !(E::IS_ACCOUNT_TABLE && c.json_key() == "session_version"))
            .collect()
    }

    /// The model's form as the edit page shows it: its fields among the
    /// `readable` columns; locked when not ticked for update in `columns`, or
    /// declared read-only or create-only.
    pub(crate) fn shape_for_edit(
        &self,
        form: &mut Forms,
        readable: &[E::Column],
        lists: &[&'static str],
        columns: &ColumnRights,
    ) {
        self.shape(
            form,
            // A list field has no column: it is shown by its name, when the
            // gate lets it be read (`lists`).
            |name| readable.iter().any(|c| c.json_key() == name) || lists.contains(&name),
            |name| {
                // The key of a row never changes, whoever edits it.
                !E::PrimaryKey::iter().any(|k| k.into_column().json_key() == name)
                    && columns.can_update(name)
                    && (self.form.is_empty() || self.form.writable_on_edit(name))
            },
        );
    }

    /// The model's form as the create page shows it: its fields; locked when
    /// not ticked for create in `columns`, or declared read-only.
    pub(crate) fn shape_for_create(&self, form: &mut Forms, columns: &ColumnRights) {
        self.shape(
            form,
            |_| true,
            |name| {
                columns.can_create(name)
                    && (self.form.is_empty() || self.form.writable_on_create(name))
            },
        );
    }

    /// The fields of the model's form `shown` lets through, locking those not
    /// `writable`. Without `.form()`, every field of the model's form; with
    /// it, only the declared ones, in their declared order, with their labels.
    /// A field left out is neither shown nor written.
    fn shape(
        &self,
        form: &mut Forms,
        shown: impl Fn(&str) -> bool,
        writable: impl Fn(&str) -> bool,
    ) {
        let kept = |name: &str| self.form.is_empty() || self.form.has_field(name);
        form.keep_fields(|name| kept(name) && shown(name));
        if !self.form.is_empty() {
            form.order_fields(|name| {
                self.form
                    .field_columns()
                    .iter()
                    .position(|c| c.json_key() == name)
            });
        }
        for (name, field) in form.fields_mut() {
            if name == CSRF_TOKEN_KEY || name == FORM_NAME_KEY {
                continue;
            }
            if !writable(name) {
                field.set_readonly(true, None);
            }
            if let Some(label) = self.form.label_of(name) {
                field.set_label(label);
            }
        }
    }
}

#[cfg(feature = "sqlite")]
#[cfg(test)]
#[path = "tests/model_admin.rs"]
mod tests;
