//! The organizer of the modifications (`BuilderOrder`): it takes what the
//! data builder answered, puts every file and every change in the order
//! the database must receive them, asks the developer about what loses
//! data, works the plan out again after their choices and checks it can
//! run, then hands an execution plan to the build. Its four steps, each in
//! its folder: `collect_data`, `treat`, `validate`, `apply`.
use super::*;
use crate::migration::utils::treat::destructive::treat::DestructiveItem;

mod apply;
mod collect_data;
mod treat;
mod validate;

use apply::ApplyOrder;
pub(crate) use apply::ExecutionPlan;
use collect_data::CollectOrder;
#[cfg(test)]
pub(in crate::migration::orchestrator) use treat::Stage;
use treat::TreatOrder;
pub use treat::drop_order;
pub(crate) use treat::{FileChanges, RunFile};
#[cfg(test)]
pub(crate) use treat::{SortOrder, creation_order, from_point, run_files, run_order};
pub(crate) use validate::Followed;
use validate::ValidateOrder;
#[cfg(test)]
pub(crate) use validate::new_key_to_later_table;

/// The organizer of a run: what the orchestrator holds, read by every
/// step.
pub(crate) struct BuilderOrder<'a> {
    orchestrator: &'a BuilderOrchestrator<'a>,
    transmit: &'a Transmit,
}

impl CollectRoute {
    /// Hands what the data builder answered to the organizer and takes its
    /// execution plan.
    pub(in crate::migration::orchestrator) fn order(
        self,
        orchestrator: &BuilderOrchestrator<'_>,
        transmit: &Transmit,
    ) -> Result<ExecutionPlan> {
        let builder = BuilderOrder {
            orchestrator,
            transmit,
        };
        let ApplyOrder { plan } = builder
            .collect(self.diff)
            .treat()
            .validate(&builder)?
            .apply();
        Ok(plan)
    }
}
