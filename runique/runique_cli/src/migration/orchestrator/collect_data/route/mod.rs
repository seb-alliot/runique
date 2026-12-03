//! Orchestrator 1.5: the way the run goes, once the answers are in.
use super::*;

/// The answers, at the point where the run goes one way or the other: on
/// to the sort when a variant found something, or to the batch of a run
/// that has nothing to migrate.
pub(crate) struct CollectRoute {
    pub(crate) diff: Diff,
}

impl Diff {
    /// Brings the answers to where the way of the run is decided.
    pub(in crate::migration::orchestrator) fn route(self) -> CollectRoute {
        CollectRoute { diff: self }
    }
}

impl CollectRoute {
    /// True when a variant found something: the run goes on to the sort.
    /// False when there is nothing to migrate: it stops there.
    pub(in crate::migration::orchestrator) fn changed(&self) -> bool {
        !self.diff.is_empty()
    }
}
