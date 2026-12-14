//! Orchestrator 4.1: the batch of a run, declared with its journal.
use super::*;
use crate::migration::utils::lib_file::lib_path;

/// The batch of a run, declared with its journal, and what the run comes to
/// once it is written.
pub(crate) struct Journal {
    pub(crate) batch: AtomicBuilder,
    pub(crate) written: WriteFiles,
}

impl Validated {
    /// Declares the batch the validation worked out, with its journal.
    /// Nothing is written yet: the journal is what lets a cut run be taken
    /// back.
    pub(in crate::migration::orchestrator) fn journal(
        self,
        orchestrator: &BuilderOrchestrator<'_>,
        transmit: &Transmit,
    ) -> Result<Journal> {
        let Migration {
            plan: execution,
            files: plan,
        } = self.migration;
        let lib = PathBuf::from(lib_path(orchestrator.migrations_path()));
        let lib_written = self.files.iter().any(|(path, _)| *path == lib);
        // Every table that changed may have been set aside.
        let result = match (plan.lib_modules.is_empty(), lib_written) {
            (false, _) => MigrateResult::FilesReady {
                modules: plan.lib_modules,
            },
            (true, true) => MigrateResult::LibUpdated,
            (true, false) => MigrateResult::NothingToMigrate,
        };
        Ok(Journal {
            // `mod.rs` of the entities folder may be in the batch.
            batch: journal(
                orchestrator.migrations_path(),
                Some(orchestrator.entities_path()),
                self.files,
            )?,
            written: WriteFiles {
                result,
                repaired: transmit.recover.repaired,
                paused: transmit.state.paused.clone(),
                refused: execution.refused,
                followed: execution.followed,
                unmigrated_types: execution.unmigrated_types,
            },
        })
    }
}
