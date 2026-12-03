//! Orchestrator 2.1: the order of the changes.
use super::*;
use crate::migration::utils::treat::destructive::treat::DestructiveItem;

mod destructive;
mod from_point;
mod order;

#[cfg(test)]
pub(crate) use from_point::from_point;
pub(crate) use from_point::{RunFile, module_of};
pub(crate) use order::SortOrder;
pub use order::drop_order;
pub(in crate::migration::orchestrator) use order::{Stage, Stages};
#[cfg(test)]
pub(crate) use order::{creation_order, run_order};

pub(crate) use destructive::Followed;
use destructive::SortDestructive;
use from_point::SortFromPoint;
pub(crate) use order::run_files;
use order::timestamp;

/// The changes of a run, in order: what the variants answered, the tables
/// in the order their migrations run, and the files of the run with what
/// each starts from; the tables set aside by the question per table.
pub(crate) struct Sequenced {
    pub(crate) diff: Diff,
    pub(crate) order: SortOrder,
    pub(crate) from_point: SortFromPoint,
    pub(crate) refused: Vec<String>,
    pub(crate) followed: Vec<Followed>,
}

impl CollectRoute {
    /// Puts the changes in order: the destructive elements asked table by
    /// table (`SortDestructive`), the tables refused set aside; then the
    /// tables that go on (`SortOrder`), the files of the run and what each
    /// starts from (`SortFromPoint`).
    pub(in crate::migration::orchestrator) fn sort(
        self,
        orchestrator: &BuilderOrchestrator<'_>,
        transmit: &Transmit,
    ) -> Result<Sequenced> {
        let SortDestructive {
            mut diff,
            state,
            refused,
            followed,
        } = SortDestructive::of(
            self.diff,
            &transmit.state,
            orchestrator.force,
            orchestrator.console,
        )?;
        let order = SortOrder::of(&state, &diff);
        resolve_renamed_keys(&order.renamed, diff.rename.keys_mut());
        let from_point = SortFromPoint::of(&diff, &order, &transmit.starting_points());
        Ok(Sequenced {
            diff,
            order,
            from_point,
            refused,
            followed,
        })
    }
}
