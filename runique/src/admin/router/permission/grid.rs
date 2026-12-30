//! The grid itself: its boxes, what the form sends back, and what the viewer may
//! give.
use std::collections::{HashMap, HashSet};

use crate::{
    admin::{
        builder::{registered::RegisteredModel, site::AdminSite},
        router::{
            context::{GridBox, GridColumn, GridTable},
            ticked_boxes::boxes,
        },
    },
    auth::{
        constants::resource_key::{FRAMEWORK_KEYS, GROUPS},
        gate::account::rights_grid::ADMIN_GROUP_RIGHTS,
        permissions::{
            ColumnRight, Permission,
            rights::{Crud, CrudAction},
        },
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

/// Whose grid a page shows and reads back, which sets the boxes it has.
#[derive(Clone, Copy)]
pub(crate) enum GridScope<'a> {
    /// An admin's: every model, the groups down to their floor.
    Admin,
    /// A group's: the developer's models alone (no group holds a right on the
    /// framework's). `giver` is the grid of the admin who sets it: he gives
    /// only what he holds, and sees nothing else, not even its name.
    Group { giver: Option<&'a [Permission]> },
}

/// The boxes one table has in a grid.
#[derive(Clone, Copy)]
enum Offer<'a> {
    All,
    /// The groups' table on an admin's grid.
    GroupFloor,
    /// What the giver holds, his full right covering an `_own` one.
    Held(&'a Permission),
}

impl<'a> GridScope<'a> {
    /// What the grid offers on the table `key`; `None` leaves it out.
    fn offer(self, key: &str) -> Option<Offer<'a>> {
        match self {
            Self::Admin if key == GROUPS => Some(Offer::GroupFloor),
            Self::Admin => Some(Offer::All),
            Self::Group { .. } if FRAMEWORK_KEYS.contains(&key) => None,
            Self::Group { giver: None } => Some(Offer::All),
            Self::Group { giver: Some(held) } => {
                held.iter().find(|p| p.resource_key == key).map(Offer::Held)
            }
        }
    }
}

impl Offer<'_> {
    fn table(self, right: Crud) -> bool {
        match self {
            Self::All => true,
            Self::GroupFloor => ADMIN_GROUP_RIGHTS.contains(&right),
            Self::Held(held) => held.crud.allows(right),
        }
    }

    /// What it offers on the column `name`: a test of each right.
    fn column(self, name: &str) -> impl Fn(Crud) -> bool {
        let held = match self {
            Self::All | Self::GroupFloor => None,
            Self::Held(held) => Some(held.column(name)),
        };
        move |right| held.is_none_or(|column| column.is_some_and(|c| c.has(right)))
    }
}

/// The models of the grid, each with what it offers on it.
fn offered<'a>(
    site: &'a AdminSite,
    scope: GridScope<'a>,
) -> impl Iterator<Item = (&'a dyn RegisteredModel, Offer<'a>)> {
    site.models()
        .filter_map(move |model| scope.offer(model.key()).map(|offer| (model, offer)))
}

/// The boxes `scope` offers, ticked from `held` (the holder's rights now). A
/// table or a column left without a box doesn't show.
pub(crate) fn grid(site: &AdminSite, held: &[Permission], scope: GridScope) -> Vec<GridTable> {
    offered(site, scope)
        .filter_map(|(model, offer)| {
            let key = model.key();
            let held = held.iter().find(|p| p.resource_key == key);
            let table: Vec<_> = Crud::ALL
                .into_iter()
                .filter(|right| offer.table(*right))
                .map(|right| {
                    (
                        t(table_label(right)).into_owned(),
                        GridBox {
                            name: table_box(key, right.name()),
                            ticked: held.is_some_and(|p| p.crud.has(right)),
                        },
                    )
                })
                .collect();
            let columns: Vec<_> = model
                .grid_columns()
                .into_iter()
                .filter_map(|column| {
                    let offers = offer.column(column);
                    let ticks = held.and_then(|p| p.column(column));
                    let shown = |right: Crud| {
                        offers(right).then(|| GridBox {
                            name: column_box(key, column, right.name()),
                            ticked: ticks.is_some_and(|c| c.has(right)),
                        })
                    };
                    let [read, create, update] = ColumnRight::RIGHTS.map(shown);
                    (read.is_some() || create.is_some() || update.is_some()).then_some(GridColumn {
                        column,
                        read,
                        create,
                        update,
                    })
                })
                .collect();
            (!table.is_empty() || !columns.is_empty()).then(|| GridTable {
                key,
                title: model.title(),
                table,
                columns,
            })
        })
        .collect()
}

/// The grid sent back, or `None` when it names a box the grid doesn't have
/// (a forged table or column, a secret, a right the giver lacks): refused
/// whole, nothing written.
pub(super) fn sent_grid(
    site: &AdminSite,
    req: &Request,
    scope: GridScope,
) -> Option<Vec<Permission>> {
    let sent: HashMap<&str, bool> = boxes(req, "t__")
        .chain(boxes(req, "c__"))
        .map(|(name, ticked)| Some((name, ticked?)))
        .collect::<Option<_>>()?;
    let mut known = HashSet::new();
    let mut grants = Vec::new();
    for (model, offer) in offered(site, scope) {
        let key = model.key();
        // A box the grid doesn't offer stays unknown: sent anyway, it refuses
        // the whole save.
        let mut ticked = |name: String| {
            let on = sent.get(name.as_str()).copied().unwrap_or(false);
            known.insert(name);
            on
        };
        let crud =
            CrudAction::from_fn(|right| offer.table(right) && ticked(table_box(key, right.name())));
        let columns = model
            .grid_columns()
            .into_iter()
            .map(|column| {
                let offers = offer.column(column);
                ColumnRight::from_fn(column, |right| {
                    offers(right) && ticked(column_box(key, column, right.name()))
                })
            })
            .collect();
        grants.push(Permission {
            resource_key: key.to_string(),
            crud,
            columns,
        });
    }
    sent.keys()
        .all(|name| known.contains(*name))
        .then_some(grants)
}

#[cfg(test)]
#[path = "tests/right_label_tests.rs"]
mod right_label_tests;

#[cfg(test)]
#[path = "tests/grid_tests.rs"]
mod grid_tests;
