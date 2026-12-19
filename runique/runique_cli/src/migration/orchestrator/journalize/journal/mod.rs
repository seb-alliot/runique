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
            waiting,
        } = self.migration;
        let lib = PathBuf::from(lib_path(orchestrator.migrations_path()));
        let lib_written = self.files.iter().any(|(path, _)| *path == lib);
        // Every table that changed may have been set aside.
        let result = match (plan.lib_modules.is_empty(), waiting, lib_written) {
            (false, ..) => MigrateResult::FilesReady {
                modules: plan.lib_modules,
            },
            (true, Waiting::Unchanged(count), _) => MigrateResult::WaitingUnchanged { count },
            (true, Waiting::Replaced(modules), _) => MigrateResult::WaitingRemoved {
                count: modules.len(),
            },
            (true, Waiting::None, true) => MigrateResult::LibUpdated,
            (true, Waiting::None, false) => MigrateResult::NothingToMigrate,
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
            },
        })
    }
}
