//! `Permission`: what an account may do on one resource, column by column.

use super::group_rights;
use crate::auth::permissions::rights::Crud;

// ─────────────────────────────────────────────────────────────────────────────
// Memory structures
// ─────────────────────────────────────────────────────────────────────────────

/// One column's rights, under its table's right: reading, creating, updating
/// that column. A column without its row is neither read nor written.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct ColumnRight {
    pub column_name: String,
    pub can_read: bool,
    pub can_create: bool,
    pub can_update: bool,
}

/// A group's permissions on a resource, as read from the database.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Permission {
    pub resource_key: String,
    pub can_create: bool,
    pub can_read: bool,
    #[serde(default)]
    pub can_read_own: bool,
    pub can_update: bool,
    pub can_delete: bool,
    pub can_update_own: bool,
    pub can_delete_own: bool,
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
            can_create: false,
            can_read: false,
            can_read_own: false,
            can_update: false,
            can_delete: false,
            can_update_own: false,
            can_delete_own: false,
            columns: Vec::new(),
        }
    }

    /// Merges `other` into `self` with logical OR on every CRUD flag.
    pub fn merge_from(&mut self, other: &Self) {
        self.can_create |= other.can_create;
        self.can_read |= other.can_read;
        self.can_read_own |= other.can_read_own;
        self.can_update |= other.can_update;
        self.can_delete |= other.can_delete;
        self.can_update_own |= other.can_update_own;
        self.can_delete_own |= other.can_delete_own;
        for col in &other.columns {
            match self
                .columns
                .iter_mut()
                .find(|c| c.column_name == col.column_name)
            {
                Some(mine) => {
                    mine.can_read |= col.can_read;
                    mine.can_create |= col.can_create;
                    mine.can_update |= col.can_update;
                }
                None => self.columns.push(col.clone()),
            }
        }
    }
}

impl Permission {
    /// What of `self` the `holder` covers: a right ticked here stays only if
    /// he has it, his full right covering an `_own` one. Nothing is derived:
    /// a full right he lacks is lost, never turned into its `_own`.
    pub(super) fn within(&self, holder: &Self) -> Self {
        Self {
            resource_key: self.resource_key.clone(),
            can_create: self.can_create && holder.allows(Crud::Create),
            can_read: self.can_read && holder.allows(Crud::Read),
            can_read_own: self.can_read_own && holder.allows(Crud::ReadOwn),
            can_update: self.can_update && holder.allows(Crud::Update),
            can_update_own: self.can_update_own && holder.allows(Crud::UpdateOwn),
            can_delete: self.can_delete && holder.allows(Crud::Delete),
            can_delete_own: self.can_delete_own && holder.allows(Crud::DeleteOwn),
            columns: self
                .columns
                .iter()
                .filter_map(|c| {
                    let h = holder
                        .columns
                        .iter()
                        .find(|h| h.column_name == c.column_name)?;
                    Some(ColumnRight {
                        column_name: c.column_name.clone(),
                        can_read: c.can_read && h.can_read,
                        can_create: c.can_create && h.can_create,
                        can_update: c.can_update && h.can_update,
                    })
                })
                .collect(),
        }
    }
}
/// One `Permission` per table from one holder's rows: the table row
/// (`column_name = ''`) gives the table rights, each column row joins that
/// table's `columns`. Column rows without a table row give nothing: the
/// table rights stay false, and a column is only read under its table right.
pub(super) fn assemble<'a>(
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
            p.can_create = m.can_create;
            p.can_read = m.can_read;
            p.can_read_own = m.can_read_own;
            p.can_update = m.can_update;
            p.can_update_own = m.can_update_own;
            p.can_delete = m.can_delete;
            p.can_delete_own = m.can_delete_own;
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

/// What a group keeps of its `rows` under `holder`, its manager's own
/// grid: each table's rights `within` his, a table he lacks dropped, a table
/// left with no right dropped with its columns. The rows to write back, as
/// the group's.
#[cfg(feature = "admin")]
pub(crate) fn group_rows_within<'a>(
    group_id: i32,
    rows: impl IntoIterator<Item = &'a group_rights::Model>,
    holder: &[group_rights::Model],
) -> Vec<group_rights::ActiveModel> {
    use sea_orm::Set;
    let holder = assemble(holder);
    let row = |key: &str, column_name: &str| group_rights::ActiveModel {
        group_id: Set(Some(group_id)),
        user_id: Set(None),
        resource_key: Set(key.to_string()),
        column_name: Set(column_name.to_string()),
        ..Default::default()
    };
    let mut kept = Vec::new();
    for perm in assemble(rows) {
        let Some(h) = holder.iter().find(|h| h.resource_key == perm.resource_key) else {
            continue;
        };
        let p = perm.within(h);
        let any = p.can_create
            || p.can_read
            || p.can_read_own
            || p.can_update
            || p.can_update_own
            || p.can_delete
            || p.can_delete_own;
        if !any {
            continue;
        }
        let mut table = row(&p.resource_key, "");
        table.can_create = Set(p.can_create);
        table.can_read = Set(p.can_read);
        table.can_read_own = Set(p.can_read_own);
        table.can_update = Set(p.can_update);
        table.can_update_own = Set(p.can_update_own);
        table.can_delete = Set(p.can_delete);
        table.can_delete_own = Set(p.can_delete_own);
        kept.push(table);
        for c in p
            .columns
            .iter()
            .filter(|c| c.can_read || c.can_create || c.can_update)
        {
            let mut column = row(&p.resource_key, &c.column_name);
            column.can_read = Set(c.can_read);
            column.can_create = Set(c.can_create);
            column.can_update = Set(c.can_update);
            column.can_read_own = Set(false);
            column.can_update_own = Set(false);
            column.can_delete = Set(false);
            column.can_delete_own = Set(false);
            kept.push(column);
        }
    }
    kept
}
