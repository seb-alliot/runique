//! `Permission`: what an account may do on one resource, column by column.
use super::{
    group_rights,
    rights::{Crud, CrudAction},
};

/// One column's rights, under its table's right: reading, creating, updating
/// that column. A column without its row is neither read nor written.
#[derive(
    Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct ColumnRight {
    pub column_name: String,
    pub can_read: bool,
    pub can_create: bool,
    pub can_update: bool,
}

impl ColumnRight {
    /// The rights a column may have, in the grid's order.
    #[cfg(feature = "admin")]
    pub(crate) const RIGHTS: [Crud; 3] = [Crud::Read, Crud::Create, Crud::Update];

    /// The column `name` with the rights `ticked` keeps.
    pub(crate) fn from_fn(name: impl Into<String>, mut ticked: impl FnMut(Crud) -> bool) -> Self {
        Self {
            column_name: name.into(),
            can_read: ticked(Crud::Read),
            can_create: ticked(Crud::Create),
            can_update: ticked(Crud::Update),
        }
    }

    /// Whether `right` is ticked; never a right a column can't have.
    pub(crate) fn has(&self, right: Crud) -> bool {
        match right {
            Crud::Read => self.can_read,
            Crud::Create => self.can_create,
            Crud::Update => self.can_update,
            Crud::ReadOwn | Crud::UpdateOwn | Crud::Delete | Crud::DeleteOwn => false,
        }
    }

    #[cfg(feature = "admin")]
    pub(crate) fn any(&self) -> bool {
        self.can_read || self.can_create || self.can_update
    }
}

/// What a group or an account may do on a resource, as read from the database.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Permission {
    pub resource_key: String,
    /// The table's rights. In JSON and in a template, its fields are the
    /// permission's own: `can_read`, `can_update_own`.
    #[serde(flatten)]
    pub crud: CrudAction,
    /// The columns this table right reaches: only those listed, never one
    /// added later until it is set.
    #[serde(default)]
    pub columns: Vec<ColumnRight>,
}

impl Permission {
    /// Creates a zeroed permission entry for a given resource key.
    pub fn zeroed(resource_key: String) -> Self {
        Self {
            resource_key,
            crud: CrudAction::default(),
            columns: Vec::new(),
        }
    }

    /// Its rights on the column `name`, when it has a row.
    pub(crate) fn column(&self, name: &str) -> Option<&ColumnRight> {
        self.columns.iter().find(|c| c.column_name == name)
    }

    /// Merges `other` into `self` with logical OR on every right.
    pub fn merge_from(&mut self, other: &Self) {
        self.crud = CrudAction::from_fn(|right| self.crud.has(right) || other.crud.has(right));
        for col in &other.columns {
            merge_column(&mut self.columns, col.clone());
        }
    }

    /// What of `self` the `holder` covers: a right ticked here stays only if
    /// he has it, his full right covering an `_own` one. Nothing is derived:
    /// a full right he lacks is lost, never turned into its `_own`.
    pub(super) fn within(&self, holder: &Self) -> Self {
        Self {
            resource_key: self.resource_key.clone(),
            crud: CrudAction::from_fn(|right| self.crud.has(right) && holder.crud.allows(right)),
            columns: self
                .columns
                .iter()
                .filter_map(|c| {
                    let h = holder.column(&c.column_name)?;
                    Some(ColumnRight::from_fn(&c.column_name, |right| {
                        c.has(right) && h.has(right)
                    }))
                })
                .collect(),
        }
    }
}

/// Adds `column` to `columns`, with logical OR on every right when it is
/// already there.
pub(super) fn merge_column(columns: &mut Vec<ColumnRight>, column: ColumnRight) {
    match columns
        .iter_mut()
        .find(|c| c.column_name == column.column_name)
    {
        Some(mine) => {
            mine.can_read |= column.can_read;
            mine.can_create |= column.can_create;
            mine.can_update |= column.can_update;
        }
        None => columns.push(column),
    }
}

/// One `Permission` per table from one holder's rows: the table row
/// (`column_name = ''`) gives the table rights, each column row joins that
/// table's `columns`. Column rows without a table row give nothing: the
/// table rights stay false, and a column is only read under its table right.
pub(crate) fn assemble<'a>(
    rows: impl IntoIterator<Item = &'a group_rights::Model>,
) -> Vec<Permission> {
    let mut perms: Vec<Permission> = Vec::new();
    for m in rows {
        let i = match perms.iter().position(|p| p.resource_key == m.resource_key) {
            Some(i) => i,
            None => {
                perms.push(Permission::zeroed(m.resource_key.clone()));
                perms.len() - 1
            }
        };
        let p = &mut perms[i];
        if m.column_name.is_empty() {
            p.crud = CrudAction {
                can_create: m.can_create,
                can_read: m.can_read,
                can_read_own: m.can_read_own,
                can_update: m.can_update,
                can_update_own: m.can_update_own,
                can_delete: m.can_delete,
                can_delete_own: m.can_delete_own,
            };
        } else {
            p.columns.push(ColumnRight {
                column_name: m.column_name.clone(),
                can_read: m.can_read,
                can_create: m.can_create,
                can_update: m.can_update,
            });
        }
    }
    perms
}

/// `grid` without what opens nothing: a table without a table right goes with
/// its columns, and so does a column without a right.
#[cfg(feature = "admin")]
pub(crate) fn what_opens(grid: impl IntoIterator<Item = Permission>) -> Vec<Permission> {
    grid.into_iter()
        .filter(|table| table.crud.any())
        .map(|mut table| {
            table.columns.retain(ColumnRight::any);
            table
        })
        .collect()
}

/// What a group keeps of its `grid` under `holder`, its manager's own grid:
/// each table's rights `within` his, a table he lacks dropped, and so is what
/// is left opening nothing.
#[cfg(feature = "admin")]
pub(crate) fn grid_within(grid: &[Permission], holder: &[Permission]) -> Vec<Permission> {
    what_opens(grid.iter().filter_map(|table| {
        let h = holder
            .iter()
            .find(|h| h.resource_key == table.resource_key)?;
        Some(table.within(h))
    }))
}
