//! Rank of an account in the administration hierarchy.
use sea_orm::{ColumnTrait, Condition};
use serde::{Deserialize, Serialize};

use crate::auth::user::{Column, Model};

#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rank {
    Member,
    Admin,
    Director,
    Superuser,
}

impl From<&Model> for Rank {
    fn from(user: &Model) -> Self {
        Rank::of(user.is_superuser, user.is_director, user.is_admin)
    }
}

impl Rank {
    /// The rank carried by three flags of `eihwaz_users`.
    pub(crate) fn of(is_superuser: bool, is_director: bool, is_admin: bool) -> Self {
        match (is_superuser, is_director, is_admin) {
            (true, _, _) => Rank::Superuser,
            (_, true, _) => Rank::Director,
            (_, _, true) => Rank::Admin,
            _ => Rank::Member,
        }
    }
    /// Accounts this rank may manage, to add to the WHERE of the write: only
    /// a strictly lower rank, so never one's own account. `None`: manages no
    /// account, refused before any write.
    pub(crate) fn manageable_accounts(self) -> Option<Condition> {
        let excluded: &[Column] = match self {
            Rank::Member => return None,
            Rank::Admin => &[Column::IsSuperuser, Column::IsDirector, Column::IsAdmin],
            Rank::Director => &[Column::IsSuperuser, Column::IsDirector],
            Rank::Superuser => &[Column::IsSuperuser],
        };
        Some(
            excluded
                .iter()
                .fold(Condition::all(), |cond, col| cond.add(col.eq(false))),
        )
    }
}
