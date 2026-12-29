//! The files of a run, built from its plan.
use super::{super::*, written};

/// The files of a run, built: the plan they were built from, the files
/// themselves, in the order of the plan, and what becomes of the migrations
/// never applied.
pub(crate) struct Migration {
    pub(crate) plan: ExecutionPlan,
    pub(crate) files: Plan,
    pub(crate) waiting: Waiting,
}

impl ExecutionPlan {
    /// Has each file of the plan written from what it changes, in the
    /// order of the plan. Nothing is written yet.
    pub(in crate::migration::orchestrator) fn build(
        self,
        orchestrator: &BuilderOrchestrator<'_>,
    ) -> Migration {
        let files = written(
            &self.files,
            orchestrator.migrations_path(),
            orchestrator.enum_storage(),
        );
        Migration {
            plan: self,
            files,
            waiting: Waiting::None,
        }
    }
}
