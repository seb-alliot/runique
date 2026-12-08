//! The status of each migration of a project: one reading, shared by the
//! commands. Three facts make a status: the migration is a module of
//! `lib.rs` or not, `seaql_migrations` records it or not, its file carries
//! the waiting mark or not. They are read here and nowhere else: a command
//! only sees the status, and does its `match` on it.
mod apply;
pub(crate) mod collect_data;
mod read_by_url;
mod read_known;
mod refuse_unknown;
mod treat;
mod validate;

use anyhow::Result;
use collect_data::CollectMigrationStatus;
pub(crate) use read_by_url::read_by_url;
pub(crate) use read_known::read_known;
pub(crate) use refuse_unknown::refuse_unknown;
use sea_orm::DatabaseConnection;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MigrationStatus {
    /// In `lib.rs`, not in the database, marked: written, never applied.
    NeverApplied,
    /// In `lib.rs`, not in the database, no mark: applied elsewhere, not on
    /// this database.
    NotAppliedHere,
    /// In `lib.rs`, in the database, marked: applied, its files not finished.
    NotFinished,
    /// In `lib.rs`, in the database, no mark: applied and finished.
    Finished,
    /// In the database, missing from `lib.rs`.
    Unknown,
}

/// A migration and the state it is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MigrationFile {
    pub(crate) name: String,
    pub(crate) status: MigrationStatus,
}

/// The migrations `files`, each named with its state.
#[cfg(test)]
pub(crate) fn migration_files(files: &[(&str, MigrationStatus)]) -> Vec<MigrationFile> {
    files
        .iter()
        .map(|(name, status)| MigrationFile {
            name: name.to_string(),
            status: *status,
        })
        .collect()
}

/// A database whose `seaql_migrations` records `versions`, oldest first.
#[cfg(all(test, feature = "sqlite"))]
pub(crate) async fn database_recording(url: &str, versions: &[&str]) -> DatabaseConnection {
    use sea_orm::{ActiveModelTrait, ConnectionTrait, Database, DbBackend, Schema, Set};
    use sea_orm_migration::seaql_migrations;

    let db = Database::connect(url).await.unwrap();
    let table = Schema::new(DbBackend::Sqlite).create_table_from_entity(seaql_migrations::Entity);
    db.execute(&table).await.unwrap();
    for version in versions {
        seaql_migrations::ActiveModel {
            version: Set(version.to_string()),
            applied_at: Set(0),
        }
        .insert(&db)
        .await
        .unwrap();
    }
    db
}

/// A `migration/src` whose `lib.rs` declares `modules` after the framework's,
/// each with its file, unmarked.
#[cfg(all(test, feature = "sqlite"))]
pub(crate) fn lib_declaring(dir: &crate::atomic::tests::TempDir, modules: &[&str]) -> String {
    let declared: String = modules.iter().map(|m| format!("mod {m};\n")).collect();
    let path = crate::migration::tests::plan_src(
        dir,
        Some(&format!("{declared}{}", crate::migration::initial_lib())),
    );
    for module in modules {
        std::fs::write(
            format!("{path}/{module}.rs"),
            "use sea_orm_migration::prelude::*;\n",
        )
        .unwrap();
    }
    path
}

/// The status of every migration: those of `lib.rs` in its order, then the
/// ones only the database knows, in the order it applied them.
pub(crate) async fn read(
    db: &DatabaseConnection,
    migrations_path: &str,
) -> Result<Vec<MigrationFile>> {
    Ok(CollectMigrationStatus::collect(db, migrations_path)
        .await?
        .treat()
        .validate()
        .apply()
        .files)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{MigrationStatus::*, *};
    use crate::{
        atomic::tests::TempDir,
        migration::{WAIT_MIGRATION, initial_lib, tests::plan_src},
        table_runique::migrations_table::FRAMEWORK_MIGRATION_NAMES,
    };

    const OWN: &str = "m20260101_000000_create_notes_table";

    /// A `migration/src` with the framework's `lib.rs`, plus `modules`, each
    /// with its file, unmarked.
    fn migrations_src(dir: &TempDir, modules: &[&str]) -> String {
        let declared: String = modules.iter().map(|m| format!("mod {m};\n")).collect();
        let path = plan_src(dir, Some(&format!("{declared}{}", initial_lib())));
        for module in modules {
            fs::write(
                format!("{path}/{module}.rs"),
                "use sea_orm_migration::prelude::*;\n",
            )
            .unwrap();
        }
        path
    }

    /// The statuses for a database that recorded `applied`, oldest first.
    fn statuses(applied: &[&str], migrations_path: &str) -> Vec<(String, MigrationStatus)> {
        let applied = applied.iter().map(|name| name.to_string()).collect();
        CollectMigrationStatus::from_applied(applied, migrations_path)
            .unwrap()
            .treat()
            .validate()
            .apply()
            .files
            .into_iter()
            .map(|file| (file.name, file.status))
            .collect()
    }

    fn named(pairs: &[(&str, MigrationStatus)]) -> Vec<(String, MigrationStatus)> {
        pairs
            .iter()
            .map(|(name, status)| (name.to_string(), *status))
            .collect()
    }

    // The mark and the database, one way and the other: the four statuses of
    // a migration `lib.rs` names.
    #[test]
    fn a_migration_of_lib_has_its_status_by_the_mark_and_the_database() {
        let dir = TempDir::new();
        let path = migrations_src(
            &dir,
            &["marked_new", "plain_new", "marked_done", "plain_done"],
        );
        for marked in ["marked_new", "marked_done"] {
            fs::write(
                format!("{path}/{marked}.rs"),
                format!("use sea_orm_migration::prelude::*;\n{WAIT_MIGRATION}\n"),
            )
            .unwrap();
        }
        for plain in ["plain_new", "plain_done"] {
            fs::write(
                format!("{path}/{plain}.rs"),
                "use sea_orm_migration::prelude::*;\n",
            )
            .unwrap();
        }

        assert_eq!(
            statuses(&["marked_done", "plain_done"], &path),
            named(&[
                ("marked_new", NeverApplied),
                ("plain_new", NotAppliedHere),
                ("marked_done", NotFinished),
                ("plain_done", Finished),
            ])
        );
    }

    // The framework's own migrations are in the database without being
    // modules of `lib.rs`: they are no migration of the project.
    #[test]
    fn the_framework_migrations_are_left_out() {
        let dir = TempDir::new();
        let path = migrations_src(&dir, &[OWN]);
        let mut applied = FRAMEWORK_MIGRATION_NAMES.to_vec();
        applied.push(OWN);

        assert_eq!(statuses(&applied, &path), named(&[(OWN, Finished)]));
        assert_eq!(
            statuses(&FRAMEWORK_MIGRATION_NAMES, &path),
            named(&[(OWN, NotAppliedHere)])
        );
    }

    // A module only declared by `lib.rs`, its file missing: its mark is
    // unknown, the reading is refused, about that file.
    #[test]
    fn a_module_of_lib_without_its_file_is_refused() {
        let dir = TempDir::new();
        let path = migrations_src(&dir, &[OWN]);
        let file = format!("{path}/{OWN}.rs");
        fs::remove_file(&file).unwrap();

        for applied in [vec![OWN.to_string()], Vec::new()] {
            let error = CollectMigrationStatus::from_applied(applied, &path)
                .err()
                .expect("a missing file is refused");
            assert_eq!(
                error.to_string(),
                runique_i18n::tf(
                    runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
                    &[file.as_str()]
                )
            );
            assert_eq!(
                crate::utils::Refusal::about_of(&error),
                [crate::utils::About::File(file.clone())]
            );
        }
    }

    #[test]
    fn a_migration_the_database_holds_and_lib_does_not_name_is_unknown() {
        let dir = TempDir::new();
        let path = migrations_src(&dir, &[]);

        assert_eq!(statuses(&[OWN], &path), named(&[(OWN, Unknown)]));
    }

    // Those of `lib.rs` first, in its order; then every unknown one, in the
    // order the database has them.
    #[test]
    fn the_unknown_ones_come_last_in_the_order_the_database_has_them() {
        let dir = TempDir::new();
        let path = migrations_src(&dir, &[OWN]);
        let applied = [
            FRAMEWORK_MIGRATION_NAMES[0],
            "m20260101_000000_gone_a",
            OWN,
            "m20260102_000000_gone_b",
        ];

        assert_eq!(
            statuses(&applied, &path),
            named(&[
                (OWN, Finished),
                ("m20260101_000000_gone_a", Unknown),
                ("m20260102_000000_gone_b", Unknown),
            ])
        );
    }

    // Nothing applied and no module: no migration at all, with or without a
    // `lib.rs`.
    #[test]
    fn nothing_applied_and_nothing_declared_is_no_migration() {
        let dir = TempDir::new();
        assert!(statuses(&[], &migrations_src(&dir, &[])).is_empty());
        assert!(statuses(&[], dir.join("nowhere").to_str().unwrap()).is_empty());
    }

    // No `lib.rs` at all: the framework's own are still left out, anything
    // else the database holds is unknown.
    #[test]
    fn without_a_lib_what_the_database_holds_is_unknown() {
        let dir = TempDir::new();
        let path = dir.join("src").to_str().unwrap().to_string();

        assert!(statuses(&FRAMEWORK_MIGRATION_NAMES, &path).is_empty());
        assert_eq!(statuses(&[OWN], &path), named(&[(OWN, Unknown)]));
    }
}
