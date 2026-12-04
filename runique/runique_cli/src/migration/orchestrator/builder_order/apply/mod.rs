//! BuilderOrder 4: the execution plan, handed to the build.
use super::*;

/// What the build writes the files from: the files of the run in the order
/// `up` runs them, each with its name, what it starts from and what it
/// changes; the tables set aside by the question per table and those that
/// followed them; the type changes not migrated yet.
#[derive(Default)]
pub(crate) struct ExecutionPlan {
    pub(crate) files: Vec<RunFile>,
    pub(crate) refused: Vec<String>,
    pub(crate) followed: Vec<Followed>,
    pub(crate) unmigrated_types: Vec<String>,
}

/// What the organizer hands back: the execution plan.
pub(in crate::migration::orchestrator) struct ApplyOrder {
    pub(in crate::migration::orchestrator) plan: ExecutionPlan,
}

impl ValidateOrder {
    /// Hands the plan the developer's choices left: nothing is worked out
    /// here.
    pub(in crate::migration::orchestrator) fn apply(self) -> ApplyOrder {
        ApplyOrder {
            plan: ExecutionPlan {
                files: self.files,
                refused: self.refused,
                followed: self.followed,
                unmigrated_types: self.unmigrated_types,
            },
        }
    }
}
