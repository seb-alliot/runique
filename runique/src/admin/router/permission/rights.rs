//! `GET/POST {admin}/users/{id}/rights`: the grid of an admin's own rights,
//! ticked by a dirigeant or the superuser, table by table, column by column.
use std::{collections::HashSet, sync::Arc};

use axum::{
    Extension,
    extract::{Path, Query},
    response::{IntoResponse, Redirect, Response},
};
use sea_orm::{ColumnTrait, DbErr, EntityTrait, QueryFilter};

use crate::{
    admin::{
        builder::{
            confirm_form::ConfirmForm,
            registered::{AdminError, RegisteredModel},
            site::AdminSite,
        },
        constants::form_names,
        router::{
            chrome,
            context::{
                Crumb, GridBox, GridColumn, GridTable, GroupSelect, ResourceRef, RightsContext,
                put, put_crumbs,
            },
            failure,
            routes::AdminState,
            unknown_resource,
        },
        template::Page,
        translation::insert_admin_messages,
    },
    auth::{
        constants::resource_key::{FRAMEWORK_KEYS, GROUPES},
        current_user::CurrentUser,
        gate::{
            Refusal,
            refusal::RefusalReason,
            rights_grid::{
                ADMIN_GROUP_RIGHTS, ColumnGrant, TableGrant, TableRights, may_set, set_admin_rights,
            },
        },
        permissions::{Permission, group::Model, group_rights, rank::Rang},
        user::{self, BuiltinUserEntity},
    },
    forms::{traits::runique_form::FormAccess, validation_form::ValidationForm},
    http::request::Request,
    schema::pk::{Pk, copy_pk},
    translation::t,
    utils::aliases::{ADb, AppResult, StrMap},
};

/// The table rights, as the grid shows and sends them.
const TABLE_RIGHTS: [&str; 7] = [
    "create",
    "read",
    "read_own",
    "update",
    "update_own",
    "delete",
    "delete_own",
];
/// The translation key of each table right's label, in `TABLE_RIGHTS`' order.
const TABLE_LABELS: [&str; 7] = [
    runique_i18n::keys::admin::rights::label::RIGHT_CREATE,
    runique_i18n::keys::admin::rights::label::RIGHT_READ,
    runique_i18n::keys::admin::rights::label::RIGHT_READ_OWN,
    runique_i18n::keys::admin::rights::label::RIGHT_UPDATE,
    runique_i18n::keys::admin::rights::label::RIGHT_UPDATE_OWN,
    runique_i18n::keys::admin::rights::label::RIGHT_DELETE,
    runique_i18n::keys::admin::rights::label::RIGHT_DELETE_OWN,
];

/// The message that names the table right `right` (`create`, `read_own`…);
/// `None` for a name that isn't one.
pub(crate) fn table_right_label(right: &str) -> Option<&'static str> {
    TABLE_RIGHTS
        .iter()
        .zip(TABLE_LABELS)
        .find(|(name, _)| **name == right)
        .map(|(_, label)| label)
}

/// The message that names the right `right` on a column: a column is read,
/// filled at creation, or changed, and nothing else.
pub(crate) fn column_right_label(right: &str) -> Option<&'static str> {
    use runique_i18n::keys::admin::rights::label;
    match right {
        "read" => Some(label::COL_READ),
        "create" => Some(label::COL_CREATE),
        "update" => Some(label::COL_UPDATE),
        _ => None,
    }
}

/// The text of a right for a page: its message, or its name when it has none.
pub(crate) fn right_text(label: Option<&'static str>, right: &str) -> String {
    label.map_or_else(|| right.to_string(), |key| t(key).into_owned())
}

fn table_box(key: &str, right: &str) -> String {
    format!("t__{key}__{right}")
}

fn column_box(key: &str, column: &str, right: &str) -> String {
    format!("c__{key}__{column}__{right}")
}

fn table_flag(row: &group_rights::Model, right: &str) -> bool {
    match right {
        "create" => row.can_create,
        "read" => row.can_read,
        "read_own" => row.can_read_own,
        "update" => row.can_update,
        "update_own" => row.can_update_own,
        "delete" => row.can_delete,
        _ => row.can_delete_own,
    }
}

/// Whether `model` belongs in the grid: every model for an admin, the
/// developer's alone for a group (no group holds a right on the framework's).
fn offered(model: &dyn RegisteredModel, for_group: bool) -> bool {
    !for_group || !FRAMEWORK_KEYS.contains(&model.key())
}

/// The grid of every model offered, ticked from `rows` (the holder's rows now).
pub(crate) fn grid(
    site: &AdminSite,
    rows: &[group_rights::Model],
    for_group: bool,
) -> Vec<GridTable> {
    site.models()
        .filter(|model| offered(*model, for_group))
        .map(|model| {
            let key = model.key();
            let row = |column: &str| {
                rows.iter()
                    .find(|r| r.resource_key == key && r.colonne == column)
            };
            let table_row = row("");
            // On an admin's grid, the groups offer their floor alone.
            let allowed =
                |right: &str| for_group || key != GROUPES || ADMIN_GROUP_RIGHTS.contains(&right);
            GridTable {
                key,
                title: model.title(),
                table: TABLE_RIGHTS
                    .iter()
                    .zip(TABLE_LABELS)
                    .filter(|(right, _)| allowed(right))
                    .map(|(right, label)| {
                        (
                            crate::translation::t(label).into_owned(),
                            GridBox {
                                name: table_box(key, right),
                                ticked: table_row.is_some_and(|r| table_flag(r, right)),
                            },
                        )
                    })
                    .collect(),
                columns: model
                    .grid_columns()
                    .into_iter()
                    .map(|column| {
                        let col_row = row(column);
                        let b = |right: &str, ticked: bool| GridBox {
                            name: column_box(key, column, right),
                            ticked,
                        };
                        GridColumn {
                            column,
                            read: Some(b("read", col_row.is_some_and(|r| r.can_read))),
                            create: Some(b("create", col_row.is_some_and(|r| r.can_create))),
                            update: Some(b("update", col_row.is_some_and(|r| r.can_update))),
                        }
                    })
                    .collect(),
            }
        })
        .collect()
}

/// The grid sent back, or `None` when it names a box the grid doesn't have
/// (a forged table or column, a secret): refused whole, nothing written.
fn sent_grid(site: &AdminSite, req: &Request, for_group: bool) -> Option<Vec<TableGrant>> {
    let sent: HashSet<&str> = req
        .prisme
        .data
        .keys()
        .map(String::as_str)
        .filter(|name| name.starts_with("t__") || name.starts_with("c__"))
        .collect();
    let mut known = HashSet::new();
    let mut grants = Vec::new();
    for model in site.models().filter(|model| offered(*model, for_group)) {
        let key = model.key();
        // A box the grid doesn't offer stays unknown: sent anyway, it refuses
        // the whole save (the groups' floor on an admin's grid).
        let floor = !for_group && key == GROUPES;
        let mut ticked = |name: String| {
            let right = name.rsplit("__").next().unwrap_or_default();
            if floor && name.starts_with("t__") && !ADMIN_GROUP_RIGHTS.contains(&right) {
                return false;
            }
            let on = sent.contains(name.as_str());
            known.insert(name);
            on
        };
        let table = TableRights {
            create: ticked(table_box(key, "create")),
            read: ticked(table_box(key, "read")),
            read_own: ticked(table_box(key, "read_own")),
            update: ticked(table_box(key, "update")),
            update_own: ticked(table_box(key, "update_own")),
            delete: ticked(table_box(key, "delete")),
            delete_own: ticked(table_box(key, "delete_own")),
        };
        let columns = model
            .grid_columns()
            .into_iter()
            .map(|column| ColumnGrant {
                column: column.to_string(),
                read: ticked(column_box(key, column, "read")),
                create: ticked(column_box(key, column, "create")),
                update: ticked(column_box(key, column, "update")),
            })
            .collect();
        grants.push(TableGrant {
            resource_key: key.to_string(),
            table,
            columns,
        });
    }
    sent.iter()
        .all(|name| known.contains(*name))
        .then_some(grants)
}

/// The path to a rights page: the list, the account or the group, the rights.
fn rights_crumbs(model: &str, list_url: &str, name: &str, sheet_url: &str) -> [Crumb; 3] {
    [
        Crumb::link(model, list_url),
        Crumb::link(name, sheet_url),
        Crumb::here(t(runique_i18n::keys::admin::rights::label::TITLE)),
    ]
}

pub(crate) async fn rights_view(
    Path((resource, id)): Path<(String, String)>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    mut req: Request,
) -> AppResult<Response> {
    let Some(model) = site.model(&resource) else {
        return unknown_resource(&resource);
    };
    let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
    if model.key() == GROUPES {
        return group_rights(id, site, admin, user, req).await;
    }
    if !model.is_account_table() {
        return failure(not_found(), &req, &admin).await;
    }
    let Ok(target) = id.parse::<Pk>() else {
        return failure(not_found(), &req, &admin).await;
    };
    let Some(account) = BuiltinUserEntity::find_by_id(&req.engine.db, copy_pk(&target)).await
    else {
        return failure(not_found(), &req, &admin).await;
    };
    if may_set(&user, &account).is_err() {
        return failure(not_found(), &req, &admin).await;
    }
    let key = model.key();
    let back = admin.paths.detail_of(&site, key, &id);

    let form = req.form::<ConfirmForm<user::Entity>>(form_names::RIGHTS);
    if !req.method.is_safe() {
        let message = match ValidationForm::try_form(form, &req).await {
            Err(_) => Err(t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned()),
            Ok(_) => match sent_grid(&site, &req, false) {
                None => Err(Refusal::new(RefusalReason::NoRight).message()),
                Some(grants) => set_admin_rights(&user, target, &grants, &req.engine.db)
                    .await
                    .map_err(|e| match e {
                        DbErr::Custom(message) => message,
                        other => {
                            tracing::error!(error = %other, "{}", crate::translation::t(runique_i18n::keys::admin::log::ADMIN_RIGHTS_GRID_WRITE_FAILED));
                            Refusal::new(RefusalReason::WriteFailed).message()
                        }
                    }),
            },
        };
        match message {
            Ok(()) => {
                req.notices
                    .success(t(runique_i18n::keys::admin::edit::info::SUCCESS))
                    .await
            }
            Err(message) => req.notices.error(message).await,
        }
        return Ok(Redirect::to(&back).into_response());
    }

    let rows = match group_rights::Entity::find()
        .filter(group_rights::Column::UserId.eq(target))
        .all(&req.engine.db)
        .await
    {
        Ok(rows) => rows,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    let form_fields = serde_json::to_value(form.forms()).unwrap_or_default();
    chrome(&mut req, &admin, &site, &user, key, Page::Rights);
    insert_admin_messages(&mut req.context, "rights");
    let list_url = admin.paths.list_of(key);
    put_crumbs(
        &mut req,
        &rights_crumbs(&model.title(), &list_url, &account.username, &back),
    );
    put(
        &mut req,
        &RightsContext {
            resource: ResourceRef::new(key, model.title()),
            resource_key: key,
            current_page: "rights",
            list_url,
            form_action: admin.paths.rights_of(key, &id),
            object_id: id,
            account_name: account.username,
            tables: grid(&site, &rows, false),
            is_group: false,
            group_select: None,
            form_fields,
            cancel_url: back,
        },
    )?;
    req.render(Page::Rights.template())
}

/// `tables` cut down to what `holder`, an admin's own grid, lets him give:
/// a table he holds no right on is left out, name included, and so is each
/// right he lacks (his full right covering an `_own` one).
fn within_holder(tables: Vec<GridTable>, holder: &[Permission]) -> Vec<GridTable> {
    tables
        .into_iter()
        .filter_map(|mut table| {
            let h = holder.iter().find(|p| p.resource_key == table.key)?;
            let holds = |right: &str| match right {
                "create" => h.can_create,
                "read" => h.can_read,
                "read_own" => h.can_read_own || h.can_read,
                "update" => h.can_update,
                "update_own" => h.can_update_own || h.can_update,
                "delete" => h.can_delete,
                _ => h.can_delete_own || h.can_delete,
            };
            table.table = table
                .table
                .into_iter()
                .zip(TABLE_RIGHTS)
                .filter(|(_, right)| holds(right))
                .map(|(entry, _)| entry)
                .collect();
            table.columns = table
                .columns
                .into_iter()
                .filter_map(|mut column| {
                    let hc = h.colonnes.iter().find(|c| c.colonne == column.column)?;
                    column.read = column.read.filter(|_| hc.can_read);
                    column.create = column.create.filter(|_| hc.can_create);
                    column.update = column.update.filter(|_| hc.can_update);
                    Some(column)
                })
                .collect();
            (!table.table.is_empty() || !table.columns.is_empty()).then_some(table)
        })
        .collect()
}

/// A group's rights: what its members may do on the developer's tables.
/// Same page as an admin's grid, written by `set_group_rights`.
async fn group_rights(
    id: String,
    site: Arc<AdminSite>,
    admin: Arc<AdminState>,
    user: CurrentUser,
    mut req: Request,
) -> AppResult<Response> {
    use crate::auth::{
        gate::rights_grid::{may_set_group, set_group_rights},
        permissions::group,
    };
    let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
    let Ok(group_id) = id.parse::<i32>() else {
        return failure(not_found(), &req, &admin).await;
    };
    let group = match group::Entity::find_by_id(group_id)
        .one(&req.engine.db)
        .await
    {
        Ok(Some(group)) => group,
        Ok(None) => return failure(not_found(), &req, &admin).await,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    if may_set_group(&user, &group).is_err() {
        return failure(not_found(), &req, &admin).await;
    }
    let key = GROUPES;
    let back = admin.paths.detail_of(&site, key, &id);

    let form = req.form::<ConfirmForm<group::Entity>>(form_names::RIGHTS);
    if !req.method.is_safe() {
        let message = match ValidationForm::try_form(form, &req).await {
            Err(_) => Err(t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned()),
            Ok(_) => match sent_grid(&site, &req, true) {
                None => Err(Refusal::new(RefusalReason::NoRight).message()),
                Some(grants) => set_group_rights(&user, group_id, &grants, &req.engine.db)
                    .await
                    .map_err(|e| match e {
                        DbErr::Custom(message) => message,
                        other => {
                            tracing::error!(error = %other, "{}", crate::translation::t(runique_i18n::keys::admin::log::GROUP_RIGHTS_GRID_WRITE_FAILED));
                            Refusal::new(RefusalReason::WriteFailed).message()
                        }
                    }),
            },
        };
        match message {
            Ok(()) => {
                req.notices
                    .success(t(runique_i18n::keys::admin::edit::info::SUCCESS))
                    .await
            }
            Err(message) => req.notices.error(message).await,
        }
        return Ok(Redirect::to(&back).into_response());
    }

    let rows = match group_rights::Entity::find()
        .filter(group_rights::Column::GroupeId.eq(group_id))
        .all(&req.engine.db)
        .await
    {
        Ok(rows) => rows,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    let title = site.model(key).map(|m| m.title()).unwrap_or_default();
    // An admin is offered only what he may give: neither a table nor a
    // column he holds no right on shows, not even by its name.
    let mut tables = grid(&site, &rows, true);
    if user.rang == Rang::Admin {
        tables = within_holder(tables, &user.droits);
    }
    let group_choices: Vec<(String, String)> = match managed_groups(&user, &req.engine.db).await {
        Ok(groups) => groups
            .into_iter()
            .map(|g| (g.id.to_string(), g.nom))
            .collect(),
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    let form_fields = serde_json::to_value(form.forms()).unwrap_or_default();
    chrome(&mut req, &admin, &site, &user, key, Page::Rights);
    insert_admin_messages(&mut req.context, "rights");
    let list_url = admin.paths.list_of(key);
    put_crumbs(
        &mut req,
        &rights_crumbs(&title, &list_url, &group.nom, &back),
    );
    let group_select = GroupSelect {
        action: admin.paths.group_select.clone(),
        choices: group_choices,
        current: id.clone(),
        sheet_url: back.clone(),
    };
    put(
        &mut req,
        &RightsContext {
            resource: ResourceRef::new(key, title),
            resource_key: key,
            current_page: "rights",
            list_url,
            form_action: admin.paths.rights_of(key, &id),
            object_id: id,
            account_name: group.nom,
            tables,
            is_group: true,
            group_select: Some(group_select),
            form_fields,
            cancel_url: back,
        },
    )?;
    req.render(Page::Rights.template())
}

/// The groups `user` may set, by name (see the gate's `managed_groups`).
pub(crate) async fn managed_groups(user: &CurrentUser, db: &ADb) -> Result<Vec<Model>, DbErr> {
    crate::auth::gate::membership::managed_groups(user, db).await
}

/// `GET {admin}/groupes/rights?groupe={id}`: the group picked in the rights
/// page's selector. Changes nothing: it sends to that group's grid, which the
/// gate checks again; a group the account may not set is refused like a
/// missing one, so its existence tells nothing.
pub(crate) async fn group_select_view(
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    Query(params): Query<StrMap>,
    req: Request,
) -> AppResult<Response> {
    use crate::auth::{gate::rights_grid::may_set_group, permissions::group};
    let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
    // Without a group, the first one the account may set, by name: the
    // list's "rights" shortcut.
    let group_id = match params.get("groupe") {
        Some(id) => match id.parse::<i32>() {
            Ok(id) => id,
            Err(_) => return failure(not_found(), &req, &admin).await,
        },
        None => match managed_groups(&user, &req.engine.db).await {
            Ok(groups) => match groups.first() {
                Some(group) => group.id,
                None => return failure(not_found(), &req, &admin).await,
            },
            Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
        },
    };
    let group = match group::Entity::find_by_id(group_id)
        .one(&req.engine.db)
        .await
    {
        Ok(Some(group)) => group,
        Ok(None) => return failure(not_found(), &req, &admin).await,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    if may_set_group(&user, &group).is_err() {
        return failure(not_found(), &req, &admin).await;
    }
    let url = admin.paths.rights_of(GROUPES, &group_id.to_string());
    Ok(Redirect::to(&url).into_response())
}

#[cfg(test)]
mod right_label_tests {
    use super::*;

    // Every table right has its message, each its own, and it exists.
    #[test]
    fn each_table_right_has_its_own_message() {
        let mut seen = std::collections::HashSet::new();
        for right in TABLE_RIGHTS {
            let key = table_right_label(right).unwrap_or_else(|| panic!("{right}: no message"));
            assert!(seen.insert(key), "{right} shares {key}");
            assert!(key.ends_with(&format!("right_{right}")), "{right}: {key}");
            assert_ne!(t(key), key, "{right}: no text for {key}");
        }
    }

    // A column has three rights; the others are the table's alone.
    #[test]
    fn a_column_has_three_rights_and_no_other() {
        for right in ["read", "create", "update"] {
            let key = column_right_label(right).unwrap_or_else(|| panic!("{right}: no message"));
            assert!(key.ends_with(&format!("col_{right}")), "{right}: {key}");
            assert_ne!(t(key), key, "{right}: no text for {key}");
            assert_ne!(Some(key), table_right_label(right), "{right}");
        }
        for right in ["delete", "read_own", "update_own", "delete_own"] {
            assert_eq!(column_right_label(right), None, "{right}");
        }
    }

    // A name that isn't a right has no message: the page shows the name,
    // never a key.
    #[test]
    fn a_name_that_is_not_a_right_is_shown_as_it_is() {
        for wrong in ["", "Create", "create ", "right_create", "admin", "creat"] {
            assert_eq!(table_right_label(wrong), None, "{wrong:?}");
            assert_eq!(column_right_label(wrong), None, "{wrong:?}");
        }
        assert_eq!(right_text(None, "publish"), "publish");
        assert_eq!(
            right_text(table_right_label("create"), "create"),
            t(runique_i18n::keys::admin::rights::label::RIGHT_CREATE)
        );
    }
}

#[cfg(test)]
mod grid_tests {
    use super::*;

    fn rights_row(key: &str, column: &str, ticked: &[&str]) -> group_rights::Model {
        let on = |right: &str| ticked.contains(&right);
        group_rights::Model {
            id: 1,
            groupe_id: None,
            user_id: None,
            resource_key: key.into(),
            colonne: column.into(),
            can_create: on("create"),
            can_read: on("read"),
            can_read_own: on("read_own"),
            can_update: on("update"),
            can_update_own: on("update_own"),
            can_delete: on("delete"),
            can_delete_own: on("delete_own"),
        }
    }

    /// Each right reads its own flag, and only it; a name that isn't a right reads the last.
    #[test]
    fn each_table_right_reads_its_own_flag_only() {
        for right in TABLE_RIGHTS {
            let only = rights_row("notes", "", &[right]);
            let none = rights_row("notes", "", &[]);
            assert!(table_flag(&only, right), "{right}: ticked");
            assert!(!table_flag(&none, right), "{right}: not ticked");
            for other in TABLE_RIGHTS.iter().filter(|o| **o != right) {
                assert!(
                    !table_flag(&only, other),
                    "{right} ticked leaks into {other}"
                );
            }
        }
    }

    fn grid_table(key: &'static str, columns: &[&'static str]) -> GridTable {
        let boxed = |name: String| GridBox {
            name,
            ticked: false,
        };
        GridTable {
            key,
            title: key.to_string(),
            table: TABLE_RIGHTS
                .iter()
                .map(|right| (right.to_string(), boxed(table_box(key, right))))
                .collect(),
            columns: columns
                .iter()
                .map(|&column| GridColumn {
                    column,
                    read: Some(boxed(column_box(key, column, "read"))),
                    create: Some(boxed(column_box(key, column, "create"))),
                    update: Some(boxed(column_box(key, column, "update"))),
                })
                .collect(),
        }
    }

    fn holder(key: &str, rights: &[&str], columns: &[(&str, bool, bool, bool)]) -> Permission {
        let on = |right: &str| rights.contains(&right);
        Permission {
            resource_key: key.into(),
            can_create: on("create"),
            can_read: on("read"),
            can_read_own: on("read_own"),
            can_update: on("update"),
            can_delete: on("delete"),
            can_update_own: on("update_own"),
            can_delete_own: on("delete_own"),
            colonnes: columns
                .iter()
                .map(
                    |(name, read, create, update)| crate::auth::permissions::ColumnRight {
                        colonne: name.to_string(),
                        can_read: *read,
                        can_create: *create,
                        can_update: *update,
                    },
                )
                .collect(),
        }
    }

    fn kept_rights(tables: &[GridTable], key: &str) -> Option<Vec<String>> {
        tables
            .iter()
            .find(|t| t.key == key)
            .map(|t| t.table.iter().map(|(label, _)| label.clone()).collect())
    }

    /// Each right a holder has is offered, nothing else; a full right covers its `_own`.
    #[test]
    fn an_admin_is_offered_the_rights_he_holds_a_full_right_covering_its_own() {
        for (held, offered) in [
            ("create", vec!["create"]),
            ("read", vec!["read_own", "read"]),
            ("read_own", vec!["read_own"]),
            ("update", vec!["update", "update_own"]),
            ("update_own", vec!["update_own"]),
            ("delete", vec!["delete", "delete_own"]),
            ("delete_own", vec!["delete_own"]),
        ] {
            let tables = within_holder(
                vec![grid_table("notes", &[])],
                &[holder("notes", &[held], &[])],
            );
            let mut got = kept_rights(&tables, "notes").unwrap_or_default();
            let mut want: Vec<String> = offered.iter().map(|s| s.to_string()).collect();
            got.sort();
            want.sort();
            assert_eq!(got, want, "holding {held}");
        }
    }

    #[test]
    fn a_table_the_holder_has_no_right_on_is_left_out_by_name() {
        let tables = within_holder(
            vec![grid_table("notes", &[]), grid_table("other", &[])],
            &[holder("notes", &["read"], &[])],
        );
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].key, "notes");
        assert!(kept_rights(&tables, "other").is_none());

        // A holder's row with no right at all keeps nothing either.
        let tables = within_holder(vec![grid_table("notes", &[])], &[holder("notes", &[], &[])]);
        assert!(tables.is_empty(), "neither table right nor column");
    }

    #[test]
    fn a_column_is_kept_by_name_with_the_rights_the_holder_has_on_it() {
        let tables = within_holder(
            vec![grid_table("notes", &["a", "b"])],
            &[holder("notes", &["read"], &[("a", true, false, true)])],
        );
        assert_eq!(tables.len(), 1);
        let columns = &tables[0].columns;
        assert_eq!(columns.len(), 1, "b: the holder has no right on it");
        assert_eq!(columns[0].column, "a");
        assert!(columns[0].read.is_some());
        assert!(columns[0].create.is_none(), "create not his");
        assert!(columns[0].update.is_some());

        let tables = within_holder(
            vec![grid_table("notes", &["a", "b"])],
            &[holder("notes", &["read"], &[("b", false, true, false)])],
        );
        let columns = &tables[0].columns;
        assert_eq!(columns.len(), 1);
        assert_eq!(columns[0].column, "b");
        assert!(columns[0].read.is_none());
        assert!(columns[0].create.is_some());
        assert!(columns[0].update.is_none());
    }

    /// A table stays while either its rights or its columns do.
    #[test]
    fn a_table_stays_while_either_its_rights_or_its_columns_stay() {
        let kept = |rights: &[&str], columns: &[(&str, bool, bool, bool)]| {
            !within_holder(
                vec![grid_table("notes", &["a"])],
                &[holder("notes", rights, columns)],
            )
            .is_empty()
        };
        assert!(kept(&["read"], &[]), "rights only");
        assert!(kept(&[], &[("a", true, false, false)]), "columns only");
        assert!(kept(&["read"], &[("a", true, false, false)]), "both");
        assert!(!kept(&[], &[]), "neither");
        // A holder's column the grid doesn't have keeps nothing.
        assert!(
            !kept(&[], &[("zzz", true, true, true)]),
            "no column in common"
        );
    }

    #[cfg(feature = "sqlite")]
    mod with_a_site {
        use super::*;
        use crate::{
            admin::builder::{model_admin::ModelAdmin, site::AdminSite},
            auth::gate::test_support::fixtures::note::Entity,
        };

        fn ticked_names(table: &GridTable) -> Vec<&str> {
            table
                .table
                .iter()
                .filter(|(_, b)| b.ticked)
                .map(|(_, b)| b.name.as_str())
                .collect()
        }

        /// A row is the one of its own table and column: another table's row, or
        /// another column's, ticks nothing here.
        #[test]
        fn the_grid_is_ticked_from_the_rows_of_its_own_table_and_column() {
            let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
            let rows = [
                rights_row("users", "", &["read", "delete"]),
                rights_row("notes", "", &["create", "update_own"]),
                rights_row("users", "owner_id", &["read", "create", "update"]),
                rights_row("notes", "owner_id", &["read", "update"]),
            ];
            let tables = grid(&site, &rows, false);
            let notes = tables.iter().find(|t| t.key == "notes").expect("notes");
            assert_eq!(
                ticked_names(notes),
                ["t__notes__create", "t__notes__update_own"]
            );
            assert_eq!(notes.columns.len(), 1);
            let column = &notes.columns[0];
            assert_eq!(column.column, "owner_id");
            assert!(column.read.as_ref().unwrap().ticked);
            assert!(!column.create.as_ref().unwrap().ticked);
            assert!(column.update.as_ref().unwrap().ticked);

            let users = tables.iter().find(|t| t.key == "users").expect("users");
            assert_eq!(ticked_names(users), ["t__users__read", "t__users__delete"]);

            let empty = grid(&site, &[], false);
            let notes = empty.iter().find(|t| t.key == "notes").unwrap();
            assert!(ticked_names(notes).is_empty());
        }

        #[test]
        fn a_group_is_offered_the_developers_tables_and_an_admin_the_groups_floor_too() {
            let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
            let for_group: Vec<_> = grid(&site, &[], true).iter().map(|t| t.key).collect();
            assert_eq!(for_group, ["notes"]);

            let for_admin = grid(&site, &[], false);
            let keys: Vec<_> = for_admin.iter().map(|t| t.key).collect();
            assert_eq!(keys, ["users", "groupes", "notes"]);
            let groupes = kept_rights(&for_admin, "groupes").unwrap();
            assert_eq!(groupes.len(), 4, "the floor alone: {groupes:?}");
            let notes = kept_rights(&for_admin, "notes").unwrap();
            assert_eq!(notes.len(), 7);
        }

        async fn request_sending(boxes: &[&str]) -> Request {
            let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
            let engine = Arc::new(crate::engine::RuniqueEngine::new(
                crate::config::RuniqueConfig::default(),
                tera::Tera::default(),
                conn,
            ));
            let mut req = Request::new(
                engine,
                tower_sessions::Session::new(
                    None,
                    Arc::new(tower_sessions::MemoryStore::default()),
                    None,
                ),
                crate::security::csrf::CsrfToken("ab".repeat(32)),
                axum::http::Method::POST,
            );
            req.prisme.data = boxes
                .iter()
                .map(|name| (name.to_string(), "1".to_string()))
                .collect();
            req
        }

        /// On an admin's grid the groups offer their floor alone: a full right
        /// on them, sent anyway, refuses the whole save before the gate.
        #[tokio::test]
        async fn a_full_right_on_the_groups_is_refused_on_an_admins_grid() {
            let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
            for right in ["read", "update", "delete"] {
                let name = table_box(GROUPES, right);
                let req = request_sending(&["t__notes__read", name.as_str()]).await;
                assert!(sent_grid(&site, &req, false).is_none(), "{right}");
            }
            for right in ["create", "read_own", "update_own", "delete_own"] {
                let name = table_box(GROUPES, right);
                let req = request_sending(&[name.as_str()]).await;
                let grants = sent_grid(&site, &req, false).unwrap_or_else(|| panic!("{right}"));
                let groupes = grants.iter().find(|g| g.resource_key == GROUPES).unwrap();
                let t = groupes.table;
                let ticked = [t.create, t.read_own, t.update_own, t.delete_own];
                assert_eq!(ticked.iter().filter(|on| **on).count(), 1, "{right}");
                assert!(!t.read && !t.update && !t.delete, "{right}");
            }
        }

        /// The floor bears on the groups' table boxes: another table's full
        /// rights stay accepted.
        #[tokio::test]
        async fn the_groups_floor_leaves_the_other_tables_alone() {
            let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
            let req = request_sending(&["t__notes__read", "t__users__delete"]).await;
            let grants = sent_grid(&site, &req, false).expect("accepted");
            let notes = grants.iter().find(|g| g.resource_key == "notes").unwrap();
            assert!(notes.table.read);
            let users = grants.iter().find(|g| g.resource_key == "users").unwrap();
            assert!(users.table.delete);
        }

        /// A group's grid has no groups table: the box is unknown there.
        #[tokio::test]
        async fn a_groups_box_is_unknown_on_a_groups_grid() {
            let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
            let name = table_box(GROUPES, "create");
            let req = request_sending(&[name.as_str()]).await;
            assert!(sent_grid(&site, &req, true).is_none());
            let req = request_sending(&["t__notes__read"]).await;
            assert!(sent_grid(&site, &req, true).is_some());
        }
    }
}
