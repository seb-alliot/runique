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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        atomic::tests::TempDir,
        utils::child::{self, Ran},
    };

    fn display(result: MigrateResult) -> Display {
        Display {
            repaired: None,
            paused: Vec::new(),
            refused: Vec::new(),
            followed: Vec::new(),
            result,
            unmigrated_types: Vec::new(),
        }
    }

    // What the parent reads: stdout and stderr are the process's own, which a
    // thread of the test run can't capture.
    #[test]
    fn child_shows() {
        let Some(case) = child::case() else {
            return;
        };
        let display = match case.as_str() {
            "everything" => Display {
                repaired: Some("some/dir".to_string()),
                paused: vec!["a".to_string(), "b".to_string()],
                refused: vec!["c".to_string()],
                followed: vec![Followed {
                    table: "d".to_string(),
                    on: "c".to_string(),
                }],
                result: MigrateResult::FilesReady {
                    modules: vec!["m1".to_string(), "m2".to_string()],
                },
                unmigrated_types: vec!["line one".to_string()],
            },
            "nothing" => display(MigrateResult::NothingToMigrate),
            "lib" => display(MigrateResult::LibUpdated),
            "ready" => display(MigrateResult::FilesReady {
                modules: vec!["m1".to_string()],
            }),
            other => panic!("unknown case {other}"),
        };
        display.show();
    }

    fn shown(case: &str) -> Ran {
        let dir = TempDir::new();
        let ran = child::run(
            concat!(module_path!(), "::child_shows"),
            case,
            dir.path(),
            &[],
        );
        assert!(ran.success, "{}", ran.stderr);
        ran
    }

    fn apply_hint() -> String {
        t(runique_i18n::keys::cli::makemigrations::hint::APPLY).into_owned()
    }

    fn files_ready(count: usize) -> String {
        tf(
            runique_i18n::keys::cli::makemigrations::info::FILES_READY,
            &[count],
        )
    }

    fn lib_updated() -> String {
        t(runique_i18n::keys::cli::makemigrations::info::LIB_UPDATED).into_owned()
    }

    fn no_changes() -> String {
        t(runique_i18n::keys::cli::makemigrations::info::NO_CHANGES).into_owned()
    }

    fn paused(tables: &str) -> String {
        tf(
            runique_i18n::keys::cli::makemigrations::info::PAUSED_TABLES,
            &[tables],
        )
    }

    fn refused(tables: &str) -> String {
        tf(
            runique_i18n::keys::cli::makemigrations::info::REFUSED_TABLES,
            &[tables],
        )
    }

    #[test]
    fn everything_the_run_came_to_is_shown() {
        let ran = shown("everything");
        assert!(
            ran.stdout.contains(&tf(
                runique_i18n::keys::cli::recover::info::RUN_REPAIRED,
                &[Path::new("some/dir").display()]
            )),
            "{}",
            ran.stdout
        );
        assert!(ran.stdout.contains(&paused("a, b")), "{}", ran.stdout);
        assert!(ran.stdout.contains(&refused("c")), "{}", ran.stdout);
        assert!(
            ran.stdout.contains(&tf(
                runique_i18n::keys::cli::makemigrations::info::FOLLOWED_TABLE,
                &["d", "c"]
            )),
            "{}",
            ran.stdout
        );
        assert!(ran.stdout.contains(&files_ready(2)), "{}", ran.stdout);
        assert!(ran.stdout.contains(&apply_hint()), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&lib_updated()), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&no_changes()), "{}", ran.stdout);
        // The type changes not migrated are told once the files are ready.
        assert!(ran.stderr.contains("line one"), "{}", ran.stderr);
    }

    // A run that found nothing says so, and says what to do next; the lists
    // that are empty say nothing.
    #[test]
    fn a_run_with_nothing_to_migrate_says_so_and_stays_quiet_otherwise() {
        let ran = shown("nothing");
        assert!(ran.stdout.contains(&no_changes()), "{}", ran.stdout);
        assert!(ran.stdout.contains(&apply_hint()), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&lib_updated()), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&files_ready(0)), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&paused("")), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&refused("")), "{}", ran.stdout);
    }

    #[test]
    fn a_run_that_only_updated_lib_says_migrations_are_pending() {
        let ran = shown("lib");
        assert!(ran.stdout.contains(&lib_updated()), "{}", ran.stdout);
        assert!(ran.stdout.contains(&apply_hint()), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&no_changes()), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&files_ready(0)), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&files_ready(1)), "{}", ran.stdout);
    }

    #[test]
    fn files_ready_counts_the_modules_and_warns_of_nothing_without_type_changes() {
        let ran = shown("ready");
        assert!(ran.stdout.contains(&files_ready(1)), "{}", ran.stdout);
        assert!(ran.stdout.contains(&apply_hint()), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&lib_updated()), "{}", ran.stdout);
        assert!(!ran.stdout.contains(&no_changes()), "{}", ran.stdout);
        assert!(
            !ran.stderr.contains(
                &t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_NOT_MIGRATED)
                    .into_owned()
            ),
            "{}",
            ran.stderr
        );
    }
}
