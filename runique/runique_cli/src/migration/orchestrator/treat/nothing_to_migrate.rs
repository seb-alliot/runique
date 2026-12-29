//! A run where nothing changed.
use super::{super::*, Migration, Waiting};

impl CollectRoute {
    /// The run found no change: no file is built, and the run goes on to
    /// the validation all the same, with an empty plan. Its batch empties
    /// the folder of the errors, drops the `sea-orm-cli migrate init`
    /// placeholder and wires the framework's tables into a `lib.rs` that
    /// lacks them: a project without a model of its own still needs them
    /// (accounts, sessions).
    pub(in crate::migration::orchestrator) fn nothing_to_migrate(self) -> Migration {
        Migration {
            plan: ExecutionPlan::default(),
            files: Plan::default(),
            waiting: Waiting::None,
        }
    }
}
