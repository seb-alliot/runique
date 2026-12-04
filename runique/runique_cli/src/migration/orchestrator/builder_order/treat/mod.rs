//! BuilderOrder 2: the changes put in order of priority: the files of the
//! enums before or after the tables, the tables in the order of their keys,
//! the names of the files and what each starts from.
use super::*;

mod from_point;
mod order;

pub(crate) use from_point::{RunFile, from_point};
#[cfg(test)]
pub(in crate::migration::orchestrator) use order::Stage;
pub use order::drop_order;
pub(in crate::migration::orchestrator::builder_order) use order::timestamp;
pub(crate) use order::{FileChanges, SortOrder, run_files};
#[cfg(test)]
pub(crate) use order::{creation_order, run_order};

/// The answers in a first order, before the developer is asked anything.
pub(in crate::migration::orchestrator) struct TreatOrder {
    pub(in crate::migration::orchestrator) diff: Diff,
    pub(in crate::migration::orchestrator) state: ReadState,
    pub(in crate::migration::orchestrator) order: SortOrder,
}

impl CollectOrder {
    /// Puts the tables in the order their migrations run.
    pub(in crate::migration::orchestrator) fn treat(self) -> TreatOrder {
        TreatOrder {
            order: SortOrder::of(&self.state, &self.diff),
            diff: self.diff,
            state: self.state,
        }
    }
}
