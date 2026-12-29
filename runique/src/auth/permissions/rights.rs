//! What a user CAN do on a resource: the rights the admin's gate and the
//! developer's own views both read.
use sea_orm::{ColumnTrait, EntityTrait};

use crate::{
    auth::{
        constants::resource_key::FRAMEWORK_KEYS,
        permissions::{ColumnRight, Permission, rank::Rank},
        user::current_user::CurrentUser,
    },
    utils::{has_several_keys, key_fields},
};

/// Everything a user may do on one resource, decided once by the rank: the
/// table's rights and, column by column, read / create / update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rights {
    pub crud: CrudAction,
    pub columns: ColumnRights,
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
            Rank::Superuser => Rights::everything(true),
            Rank::Director => Rights::everything(false),
            Rank::Admin => Rights::granted(self.rights.iter().find(|p| p.resource_key == key)),
            Rank::Member if FRAMEWORK_KEYS.contains(&key) => Rights::granted(None),
            Rank::Member => Rights::granted(self.groups_union(key).as_ref()),
        }
    }
}

impl Rights {
    fn everything(bypass: bool) -> Self {
        Self {
            crud: CrudAction {
                is_superuser: bypass,
                ..CrudAction::everything()
            },
            columns: ColumnRights::All,
        }
    }

    fn granted(right: Option<&Permission>) -> Self {
        match right {
            Some(p) => Self {
                crud: CrudAction::from(p),
                columns: ColumnRights::Only(p.columns.clone()),
            },
            None => Self {
                crud: CrudAction::default(),
                columns: ColumnRights::Only(Vec::new()),
            },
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

/// The user's rights on one resource. A superuser has every right.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CrudAction {
    pub can_create: bool,
    pub can_read: bool,
    /// Stored in `eihwaz_rights.can_read_own`, set from the rights grid.
    pub can_read_own: bool,
    pub can_update: bool,
    pub can_update_own: bool,
    pub can_delete: bool,
    pub can_delete_own: bool,
    pub is_superuser: bool,
}

/// The `can_*` field that holds the right `$right`, on whatever has the seven of
/// them: `flag_of!(right, self)` reads it, `flag_of!(right, &mut self)` borrows it.
macro_rules! flag_of {
    ($right:expr, $($holder:tt)+) => {
        match $right {
            Crud::Create => $($holder)+.can_create,
            Crud::Read => $($holder)+.can_read,
            Crud::ReadOwn => $($holder)+.can_read_own,
            Crud::Update => $($holder)+.can_update,
            Crud::UpdateOwn => $($holder)+.can_update_own,
            Crud::Delete => $($holder)+.can_delete,
            Crud::DeleteOwn => $($holder)+.can_delete_own,
        }
    };
}
#[cfg(feature = "admin")]
pub(super) use flag_of;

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
}

impl CrudAction {
    /// The table's rights of `user` on `key`, as [`CurrentUser::rights_on`]
    /// decides them.
    pub fn resolve(user: &CurrentUser, key: &str) -> Self {
        user.rights_on(key).crud
    }

    fn everything() -> Self {
        Self {
            can_create: true,
            can_read: true,
            can_read_own: true,
            can_update: true,
            can_update_own: true,
            can_delete: true,
            can_delete_own: true,
            is_superuser: true,
        }
    }

    pub fn has(&self, right: Crud) -> bool {
        flag_of!(right, self)
    }
}

impl Permission {
    /// Whether this grid lets its holder do or give `right`: ticked, or, for an
    /// `_own` right, covered by the full one.
    #[must_use]
    pub fn allows(&self, right: Crud) -> bool {
        let ticked = CrudAction::from(self);
        ticked.has(right) || right.full().is_some_and(|full| ticked.has(full))
    }
}

impl From<&Permission> for CrudAction {
    fn from(p: &Permission) -> Self {
        Self {
            can_create: p.can_create,
            can_read: p.can_read,
            can_read_own: p.can_read_own,
            can_update: p.can_update,
            can_update_own: p.can_update_own,
            can_delete: p.can_delete,
            can_delete_own: p.can_delete_own,
            is_superuser: false,
        }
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
    /// The columns `user` may read on `key`, as [`CurrentUser::rights_on`]
    /// decides them.
    pub fn resolve(user: &CurrentUser, key: &str) -> Self {
        user.rights_on(key).columns.readable()
    }

    pub fn allows(&self, column: &str) -> bool {
        match self {
            Self::All => true,
            Self::Only(cols) => cols.iter().any(|c| c == column),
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
