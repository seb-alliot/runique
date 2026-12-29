//! The files of a run put in order.
use super::{super::*, ExecutionPlan, apply::ApplyOrder};

/// The organizer of a run: what the orchestrator holds, read by every
/// step.
pub(crate) struct BuilderOrder<'a> {
    pub(super) orchestrator: &'a BuilderOrchestrator<'a>,
    pub(super) transmit: &'a Transmit,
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
