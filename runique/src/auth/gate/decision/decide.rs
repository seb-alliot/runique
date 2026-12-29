//! The gate's decision on one row, without the database: the async gate
//! looks up what it needs (owner), then asks here.
use sea_orm::Condition;

use super::{
    operation::AdminOperation,
    refusal::{Refusal, RefusalReason},
    rights::CrudAction,
};
use crate::auth::permissions::rank::Rank;

/// Who owns the targeted row, as the gate read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ownership {
    /// No row (create) or no owner column: `_own` rights never open anything.
    NotApplicable,
    Owner,
    NotOwner,
}

/// Group rights for the operation `O`: the full right, or the `_own` right
/// on a row the user owns.
pub fn rights_allow<O: AdminOperation>(
    rights: &CrudAction,
    ownership: Ownership,
) -> Result<(), Refusal> {
    if rights.has(O::RIGHT) {
        return Ok(());
    }
    match O::RIGHT_OWN {
        Some(own) if rights.has(own) => match ownership {
            Ownership::Owner => Ok(()),
            Ownership::NotOwner | Ownership::NotApplicable => {
                Err(Refusal::new(RefusalReason::NotOwner))
            }
        },
        _ => Err(Refusal::new(RefusalReason::NoRight)),
    }
}

/// The accounts `rank` may reach through `O`, as a condition for the write:
/// nothing to add if `O` doesn't protect accounts, refused if the rank
/// manages none. The target's rank is never read beforehand: the condition
/// in the write's WHERE is the check.
pub fn rank_allows<O: AdminOperation>(rank: Rank) -> Result<Option<Condition>, Refusal> {
    if !O::PROTECTS_RANK {
        return Ok(None);
    }
    rank.manageable_accounts()
        .map(Some)
        .ok_or_else(|| Refusal::new(RefusalReason::RankTooLow))
}

#[cfg(test)]
#[path = "tests/decide.rs"]
mod tests;
