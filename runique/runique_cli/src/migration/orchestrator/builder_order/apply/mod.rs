//! BuilderOrder 4: the execution plan, handed to the build.
use super::{
    treat::{from_point, run_files, timestamp},
    *,
};

/// What the build writes the files from: the files of the run in the order
/// `up` runs them, each with its name, what it starts from and what it
/// changes; the tables set aside by the question per table and those that
/// followed them; the type changes not migrated yet.
pub(crate) struct ExecutionPlan {
    pub(crate) files: Vec<RunFile>,
    pub(crate) refused: Vec<String>,
    pub(crate) followed: Vec<Followed>,
    pub(crate) unmigrated_types: Vec<String>,
}

impl ValidateOrder {
    /// Lists the files of the run on the answers and the order of the
    /// tables, and says which migration each starts from among the
    /// migrations of the project and the files before it. The files are
    /// named here: with the first second, from now on, that no migration of
    /// the project carries, a migration that was applied being never
    /// written again.
    pub(in crate::migration::orchestrator) fn apply(
        self,
        builder: &BuilderOrder<'_>,
    ) -> Result<ExecutionPlan> {
        let starting_points = builder.transmit.starting_points();
        let timestamp = timestamp(Utc::now(), &starting_points);
        Ok(ExecutionPlan {
            files: from_point(
                run_files(&timestamp, &self.diff, &self.order),
                &starting_points,
            ),
            refused: self.refused,
            followed: self.followed,
            unmigrated_types: self.diff.unmigrated_types,
        })
    }
}
