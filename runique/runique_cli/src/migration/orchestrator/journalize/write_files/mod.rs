use super::*;

#[cfg(test)]
mod commit_plan;

#[cfg(test)]
pub(in crate::migration::orchestrator) use commit_plan::commit_plan;

/// What a run comes to.
pub(crate) enum MigrateResult {
    /// No variant found anything.
    NothingToMigrate,
    /// No file written, but `lib.rs` rewritten: it registers migrations the
    /// database doesn't have yet, such as a framework migration it lacked.
    LibUpdated,
    /// The files of the run are written: the modules `lib.rs` registers.
    FilesReady { modules: Vec<String> },
    /// The migrations never applied already say what the run found: that many
    /// stay as they are.
    WaitingUnchanged { count: usize },
    /// Nothing is left to migrate: that many migrations never applied are
    /// taken away.
    WaitingRemoved { count: usize },
}

/// The batch of a run, written, and what the run came to: what the
/// orchestrator hands back to the master, which shows it.
pub(crate) struct WriteFiles {
    pub(crate) result: MigrateResult,
    /// True when a run the power cut short was taken back before this one.
    pub(crate) repaired: bool,
    /// The tables of the models set aside: the master names them.
    pub(crate) paused: Vec<String>,
    /// The tables set aside for this run, their destructive changes refused.
    pub(crate) refused: Vec<String>,
    /// The tables that followed one of them.
    pub(crate) followed: Vec<Followed>,
}

impl Journal {
    /// Writes the batch: all of it, or the project as it was.
    pub(in crate::migration::orchestrator) fn write(self) -> Result<WriteFiles> {
        write_files(self.batch)?;
        Ok(self.written)
    }
}
