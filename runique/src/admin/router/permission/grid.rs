//! The grid itself: its boxes, what the form sends back, and what the viewer may
//! give.
use std::collections::HashSet;

use crate::{
    admin::{
        builder::{registered::RegisteredModel, site::AdminSite},
        router::context::{GridBox, GridColumn, GridTable},
    },
    auth::{
        constants::resource_key::{FRAMEWORK_KEYS, GROUPS},
        gate::account::rights_grid::{ADMIN_GROUP_RIGHTS, ColumnGrant, TableGrant, TableRights},
        permissions::{Permission, group_rights, rights::Crud},
    },
    http::request::Request,
    translation::t,
};

/// The translation key of a table right's label.
fn table_label(right: Crud) -> &'static str {
    use runique_i18n::keys::admin::rights::label;
    match right {
        Crud::Create => label::RIGHT_CREATE,
        Crud::Read => label::RIGHT_READ,
        Crud::ReadOwn => label::RIGHT_READ_OWN,
        Crud::Update => label::RIGHT_UPDATE,
        Crud::UpdateOwn => label::RIGHT_UPDATE_OWN,
        Crud::Delete => label::RIGHT_DELETE,
        Crud::DeleteOwn => label::RIGHT_DELETE_OWN,
    }
}

/// The message that names the table right `right` (`create`, `read_own`…);
/// `None` for a name that isn't one.
pub(crate) fn table_right_label(right: &str) -> Option<&'static str> {
    Crud::ALL
        .into_iter()
        .find(|known| known.name() == right)
        .map(table_label)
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
                    .find(|r| r.resource_key == key && r.column_name == column)
            };
            let table_row = row("");
            // On an admin's grid, the groups offer their floor alone.
            let allowed =
                |right: Crud| for_group || key != GROUPS || ADMIN_GROUP_RIGHTS.contains(&right);
            GridTable {
                key,
                title: model.title(),
                table: Crud::ALL
                    .into_iter()
                    .filter(|right| allowed(*right))
                    .map(|right| {
                        (
                            t(table_label(right)).into_owned(),
                            GridBox {
                                name: table_box(key, right.name()),
                                ticked: table_row.is_some_and(|r| r.has(right)),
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
pub(super) fn sent_grid(
    site: &AdminSite,
    req: &Request,
    for_group: bool,
) -> Option<Vec<TableGrant>> {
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
        let floor = !for_group && key == GROUPS;
        let mut ticked = |name: String| {
            let on = sent.contains(name.as_str());
            known.insert(name);
            on
        };
        let table = TableRights::ticked_by(|right| {
            (!floor || ADMIN_GROUP_RIGHTS.contains(&right)) && ticked(table_box(key, right.name()))
        });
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

/// `tables` cut down to what `holder`, an admin's own grid, lets him give:
/// a table he holds no right on is left out, name included, and so is each
/// right he lacks (his full right covering an `_own` one).
pub(super) fn within_holder(tables: Vec<GridTable>, holder: &[Permission]) -> Vec<GridTable> {
    tables
        .into_iter()
        .filter_map(|mut table| {
            let h = holder.iter().find(|p| p.resource_key == table.key)?;
            table.table = table
                .table
                .into_iter()
                .zip(Crud::ALL)
                .filter(|(_, right)| h.allows(*right))
                .map(|(entry, _)| entry)
                .collect();
            table.columns = table
                .columns
                .into_iter()
                .filter_map(|mut column| {
                    let hc = h.columns.iter().find(|c| c.column_name == column.column)?;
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

#[cfg(test)]
#[path = "tests/right_label_tests.rs"]
mod right_label_tests;

#[cfg(test)]
#[path = "tests/grid_tests.rs"]
mod grid_tests;
