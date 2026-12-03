//! Orchestrator 4.1: the batch of a run, declared with its journal.
use super::*;
use crate::atomic::AtomicBuilder;
use crate::migration::utils::lib_file::SEA_ORM_CLI_PLACEHOLDER_MODULE;
use crate::migration::utils::{MAKEMIGRATIONS, error_files, errors_dir};
use std::path::Path;

/// Declares the batch of `plan` and its journal: the generated files, the
/// `lib.rs` that registers them, the
/// placeholder of `sea-orm-cli migrate init` taken away, and the folder of
/// the errors emptied. Nothing is written
/// yet: the journal is what lets a cut run be taken back.
pub(crate) fn journal_plan(plan: &Plan, migrations_path: &str) -> Result<AtomicBuilder> {
    let mut files = Vec::new();
    for (path, content) in &plan.files {
        files.push((
            PathBuf::from(path),
            SourceItems::Bytes(content.clone().into_bytes()),
        ));
    }
    if let Some(lib) = planned_lib(migrations_path, &plan.lib_modules, &[])? {
        files.push((
            PathBuf::from(lib_path(migrations_path)),
            SourceItems::Bytes(lib.into_bytes()),
        ));
    }
    // `sea-orm-cli migrate init` always leaves this placeholder behind, and
    // the `lib.rs` of the batch doesn't name it: it goes with the batch,
    // whether `lib.rs` pre-existed or not.
    let placeholder = format!("{migrations_path}/{SEA_ORM_CLI_PLACEHOLDER_MODULE}.rs");
    if Path::new(&placeholder).exists() {
        files.push((PathBuf::from(placeholder), SourceItems::Remove));
    }
    // A run that comes this far was refused nothing: what a refused run
    // left in `errors/makemigrations/` goes with the batch.
    files.extend(error_files(
        &errors_dir(migrations_path, MAKEMIGRATIONS),
        &[],
        "",
    ));
    Ok(journal(migrations_path, None, files)?)
}

/// The batch of a run, declared with its journal, and what the run comes to
/// once it is written.
pub(crate) struct Journal {
    pub(crate) batch: AtomicBuilder,
    pub(crate) written: WriteFiles,
}

impl Validated {
    /// Declares the batch of the run: the files the build made, in the
    /// order of the list of the run, with `lib.rs`. No file of a migration is ever written over: the read
    /// stopped the run on a migration that is not applied and finished.
    pub(in crate::migration::orchestrator) fn journal(
        self,
        orchestrator: &BuilderOrchestrator<'_>,
        transmit: &Transmit,
    ) -> Result<Journal> {
        let Migration { sequenced, stages } = self.migration;
        let plan = stages.in_order(&sequenced.from_point.from);
        // Every table that changed may have been set aside.
        let result = match sequenced.diff.is_empty() {
            true => MigrateResult::NothingToMigrate,
            false => MigrateResult::FilesReady {
                modules: plan.lib_modules.clone(),
            },
        };
        Ok(Journal {
            batch: journal_plan(&plan, orchestrator.migrations_path())?,
            written: WriteFiles {
                result,
                repaired: transmit.recover.repaired,
                paused: transmit.state.paused.clone(),
                refused: sequenced.refused,
                followed: sequenced.followed,
                unmigrated_types: sequenced.diff.unmigrated_types,
            },
        })
    }
}

impl CollectRoute {
    /// The run found no change. A batch is declared all the same: the
    /// folder of the errors emptied.
    ///
    /// A project without a model of its own still needs the framework's
    /// tables (accounts, sessions): wired into `lib.rs` even then, and the
    /// `sea-orm-cli migrate init` placeholder dropped.
    pub(in crate::migration::orchestrator) fn nothing_to_migrate(
        self,
        orchestrator: &BuilderOrchestrator<'_>,
        transmit: &Transmit,
    ) -> Result<Journal> {
        Ok(Journal {
            batch: journal_plan(&Plan::default(), orchestrator.migrations_path())?,
            written: WriteFiles {
                result: MigrateResult::NothingToMigrate,
                repaired: transmit.recover.repaired,
                paused: transmit.state.paused.clone(),
                refused: Vec::new(),
                followed: Vec::new(),
                unmigrated_types: Vec::new(),
            },
        })
    }
}
