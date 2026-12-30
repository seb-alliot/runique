//! What a user CAN do on a resource: the rights the admin's gate and the
//! developer's own views both read.
use sea_orm::{ColumnTrait, EntityTrait};

use crate::{
    auth::{
        constants::resource_key::FRAMEWORK_KEYS,
        permissions::{ColumnRight, Permission, permission::merge_column, rank::Rank},
        user::current_user::CurrentUser,
    },
    utils::{has_several_keys, key_fields},
};

/// Everything a user may do on one resource, decided once by the rank: the
/// table's rights and, column by column, read / create / update.
///
/// A member's groups add up, each within its own rights: a column ticked in
/// a group that only gives `read_own` is read on his own rows, even when
/// another group opens every row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rights {
    pub crud: CrudAction,
    /// The columns every row opens, whoever owns it.
    pub columns: ColumnRights,
    /// The columns his own rows open: those of `columns`, and those an
    /// `_own` right gives.
    pub own_columns: ColumnRights,
}

/// Per column: read, create, update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColumnRights {
    /// The superuser and the director: every column.
    All,
    /// Everyone else: the columns ticked, nothing added later until it is.
    Only(Vec<ColumnRight>),
}

impl CurrentUser {
    /// What this user may do on `key`. The rank alone picks the source: the
    /// admin's own grid, the member's groups, never a group on a framework
    /// table. The only way to ask; the admin's gate asks it too.
    #[must_use]
    pub fn rights_on(&self, key: &str) -> Rights {
        match self.rank {
            Rank::Superuser | Rank::Director => Rights::everything(),
            Rank::Admin => Rights::granted(self.rights.iter().find(|p| p.resource_key == key)),
            Rank::Member if FRAMEWORK_KEYS.contains(&key) => Rights::granted(None),
            Rank::Member => Rights::granted(
                self.groups
                    .iter()
                    .flat_map(|g| &g.permissions)
                    .filter(|p| p.resource_key == key),
            ),
        }
    }
}

impl Rights {
    fn everything() -> Self {
        Self {
            crud: CrudAction::from_fn(|_| true),
            columns: ColumnRights::All,
            own_columns: ColumnRights::All,
        }
    }

    /// What `permissions` give together, each column with the table right of
    /// the permission that ticks it, never another's.
    fn granted<'a>(permissions: impl IntoIterator<Item = &'a Permission>) -> Self {
        let mut crud = CrudAction::default();
        let (mut columns, mut own_columns) = (Vec::new(), Vec::new());
        for p in permissions {
            crud = CrudAction::from_fn(|right| crud.has(right) || p.crud.has(right));
            for c in &p.columns {
                merge_column(
                    &mut columns,
                    ColumnRight::from_fn(&c.column_name, |right| c.has(right) && p.crud.has(right)),
                );
                merge_column(
                    &mut own_columns,
                    ColumnRight::from_fn(&c.column_name, |right| {
                        c.has(right) && p.crud.on_some_row(right)
                    }),
                );
            }
        }
        Self {
            crud,
            columns: ColumnRights::Only(columns),
            own_columns: ColumnRights::Only(own_columns),
        }
    }

    /// The columns of a row, `own` when it belongs to the account.
    #[must_use]
    pub fn columns_of(&self, own: bool) -> &ColumnRights {
        match own {
            true => &self.own_columns,
            false => &self.columns,
        }
    }

    /// Whether his own rows let him write a column the others don't.
    pub(crate) fn writes_more_on_own_rows(&self) -> bool {
        match &self.own_columns {
            ColumnRights::All => false,
            ColumnRights::Only(own) => own
                .iter()
                .any(|c| c.can_update && !self.columns.can_update(&c.column_name)),
        }
    }
}

impl ColumnRights {
    pub fn readable(&self) -> ReadableColumns {
        match self {
            Self::All => ReadableColumns::All,
            Self::Only(cols) => ReadableColumns::Only(
                cols.iter()
                    .filter(|c| c.can_read)
                    .map(|c| c.column_name.clone())
                    .collect(),
            ),
        }
    }

    pub fn can_create(&self, column: &str) -> bool {
        self.ticked(column, |c| c.can_create)
    }

    pub fn can_update(&self, column: &str) -> bool {
        self.ticked(column, |c| c.can_update)
    }

    fn ticked(&self, column: &str, right: impl Fn(&ColumnRight) -> bool) -> bool {
        match self {
            Self::All => true,
            Self::Only(cols) => cols.iter().any(|c| c.column_name == column && right(c)),
        }
    }
}

/// The seven rights on one table.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
)]
pub struct CrudAction {
    pub can_create: bool,
    pub can_read: bool,
    #[serde(default)]
    pub can_read_own: bool,
    pub can_update: bool,
    pub can_update_own: bool,
    pub can_delete: bool,
    pub can_delete_own: bool,
}

/// One right, as an operation asks for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crud {
    Create,
    Read,
    ReadOwn,
    Update,
    UpdateOwn,
    Delete,
    DeleteOwn,
}

impl Crud {
    /// Every table right, in the order the grid shows them.
    pub const ALL: [Self; 7] = [
        Self::Create,
        Self::Read,
        Self::ReadOwn,
        Self::Update,
        Self::UpdateOwn,
        Self::Delete,
        Self::DeleteOwn,
    ];

    /// Its name in the grid's form, the history and the messages.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Read => "read",
            Self::ReadOwn => "read_own",
            Self::Update => "update",
            Self::UpdateOwn => "update_own",
            Self::Delete => "delete",
            Self::DeleteOwn => "delete_own",
        }
    }

    /// The full right behind an `_own` one; `None` for a right that already is.
    const fn full(self) -> Option<Self> {
        match self {
            Self::ReadOwn => Some(Self::Read),
            Self::UpdateOwn => Some(Self::Update),
            Self::DeleteOwn => Some(Self::Delete),
            Self::Create | Self::Read | Self::Update | Self::Delete => None,
        }
    }

    /// The `_own` right a full one covers, if it has one.
    const fn own(self) -> Option<Self> {
        match self {
            Self::Read => Some(Self::ReadOwn),
            Self::Update => Some(Self::UpdateOwn),
            Self::Delete => Some(Self::DeleteOwn),
            Self::Create | Self::ReadOwn | Self::UpdateOwn | Self::DeleteOwn => None,
        }
    }
}

impl CrudAction {
    /// The table's rights of `user` on `key`, as [`CurrentUser::rights_on`]
    /// decides them.
    pub fn resolve(user: &CurrentUser, key: &str) -> Self {
        user.rights_on(key).crud
    }

    /// The rights for which `ticked` is true.
    pub fn from_fn(mut ticked: impl FnMut(Crud) -> bool) -> Self {
        Self {
            can_create: ticked(Crud::Create),
            can_read: ticked(Crud::Read),
            can_read_own: ticked(Crud::ReadOwn),
            can_update: ticked(Crud::Update),
            can_update_own: ticked(Crud::UpdateOwn),
            can_delete: ticked(Crud::Delete),
            can_delete_own: ticked(Crud::DeleteOwn),
        }
    }

    /// Whether `right` itself is ticked.
    pub fn has(&self, right: Crud) -> bool {
        match right {
            Crud::Create => self.can_create,
            Crud::Read => self.can_read,
            Crud::ReadOwn => self.can_read_own,
            Crud::Update => self.can_update,
            Crud::UpdateOwn => self.can_update_own,
            Crud::Delete => self.can_delete,
            Crud::DeleteOwn => self.can_delete_own,
        }
    }

    /// Whether these rights let their holder do or give `right`: ticked, or,
    /// for an `_own` right, covered by the full one.
    #[must_use]
    pub fn allows(&self, right: Crud) -> bool {
        self.has(right) || right.full().is_some_and(|full| self.has(full))
    }

    /// Whether `right` opens at least the account's own rows: the full right,
    /// or its `_own`.
    #[must_use]
    pub fn on_some_row(&self, right: Crud) -> bool {
        self.has(right) || right.own().is_some_and(|own| self.has(own))
    }

    /// Whether any right is ticked.
    #[must_use]
    pub fn any(&self) -> bool {
        Crud::ALL.into_iter().any(|right| self.has(right))
    }
}

/// The columns a user may read on a model, bayond its primary key (always readable).
/// Checked by the gate only under the table's read right, so a column is read with rights AND its own row:
/// nothing added later shows until it is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadableColumns {
    /// The superuser and the Director: every column (the builder still keeps the secret on out)
    All,
    /// Everyone else: these columns only.
    Only(Vec<String>),
}

impl ReadableColumns {
    /// The columns `user` may read on every row of `key`, as
    /// [`CurrentUser::rights_on`] decides them.
    pub fn resolve(user: &CurrentUser, key: &str) -> Self {
        user.rights_on(key).columns.readable()
    }

    pub fn allows(&self, column: &str) -> bool {
        match self {
            Self::All => true,
            Self::Only(cols) => cols.iter().any(|c| c == column),
        }
    }

    /// Whether these columns hold one `others` doesn't.
    pub(crate) fn exceeds(&self, others: &Self) -> bool {
        match self {
            Self::All => *others != Self::All,
            Self::Only(cols) => cols.iter().any(|c| !others.allows(c)),
        }
    }

    /// `cols` reduced to what may be read, in their order. The key always
    /// passes, being what a row is named by, unless it is made of several
    /// columns: those are data of the row, each with its right.
    pub fn preserve<E: EntityTrait>(&self, cols: &[E::Column]) -> Vec<E::Column> {
        cols.iter()
            .copied()
            .filter(|c| {
                (!has_several_keys::<E>() && key_fields::<E>().any(|key| key == c.json_key()))
                    || self.allows(c.json_key())
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "tests/rights.rs"]
mod tests;
