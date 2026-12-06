//! Master 4.3: what is shown to the developer.
mod errors_link;
mod refused;
mod run_repaired;
mod show_applied;
mod warn_unmigrated_type_changes;

use std::path::Path;

use errors_link::errors_link;
pub(in crate::master) use refused::refused;
pub(crate) use run_repaired::run_repaired;
use runique_i18n::{t, tf};
pub(crate) use show_applied::show_applied;
pub(crate) use warn_unmigrated_type_changes::warn_unmigrated_type_changes;

use crate::migration::orchestrator::{Followed, MigrateResult, WriteFiles};

/// What `makemigrations` came to, as the master shows it once the command
/// is done: nothing is shown before.
pub(crate) struct Display {
    /// The folder of the migrations, when a run the power cut short was
    /// taken back there before this one.
    repaired: Option<String>,
    /// The tables of the models set aside (`managed: false`).
    paused: Vec<String>,
    /// The tables set aside for this run, their destructive changes refused.
    refused: Vec<String>,
    /// The tables that followed one of them.
    followed: Vec<Followed>,
    result: MigrateResult,
    /// The type changes that are not migrated yet, one line each.
    unmigrated_types: Vec<String>,
}

impl Display {
    /// What the orchestrator handed back, for the project whose migrations
    /// are in `migrations_path`.
    pub(in crate::master) fn of(written: WriteFiles, migrations_path: &str) -> Self {
        Self {
            repaired: written.repaired.then(|| migrations_path.to_string()),
            paused: written.paused,
            refused: written.refused,
            followed: written.followed,
            result: written.result,
            unmigrated_types: written.unmigrated_types,
        }
    }

    /// Shows it: the run taken back, the tables set aside, those refused
    /// for this run and those that followed them, then what the run came
    /// to.
    pub(in crate::master) fn show(&self) {
        if let Some(folder) = &self.repaired {
            run_repaired(Path::new(folder));
        }
        if !self.paused.is_empty() {
            println!(
                "{}",
                tf(
                    runique_i18n::keys::cli::makemigrations::info::PAUSED_TABLES,
                    &[self.paused.join(", ")]
                )
            );
        }
        if !self.refused.is_empty() {
            println!(
                "{}",
                tf(
                    runique_i18n::keys::cli::makemigrations::info::REFUSED_TABLES,
                    &[self.refused.join(", ")]
                )
            );
        }
        for Followed { table, on } in &self.followed {
            println!(
                "{}",
                tf(
                    runique_i18n::keys::cli::makemigrations::info::FOLLOWED_TABLE,
                    &[table, on]
                )
            );
        }
        match &self.result {
            MigrateResult::NothingToMigrate => {
                // Silent, a run looked like it did nothing at all; the
                // framework's tables may still be waiting to be applied.
                println!(
                    "{}",
                    t(runique_i18n::keys::cli::makemigrations::info::NO_CHANGES)
                );
                println!(
                    "{}",
                    t(runique_i18n::keys::cli::makemigrations::hint::APPLY)
                );
            }
            MigrateResult::LibUpdated => {
                println!(
                    "{}",
                    t(runique_i18n::keys::cli::makemigrations::info::LIB_UPDATED)
                );
                println!(
                    "{}",
                    t(runique_i18n::keys::cli::makemigrations::hint::APPLY)
                );
            }
            MigrateResult::FilesReady { modules } => {
                println!(
                    "{}",
                    tf(
                        runique_i18n::keys::cli::makemigrations::info::FILES_READY,
                        &[modules.len()]
                    )
                );
                println!(
                    "{}",
                    t(runique_i18n::keys::cli::makemigrations::hint::APPLY)
                );
                warn_unmigrated_type_changes(&self.unmigrated_types);
            }
        }
    }
}
