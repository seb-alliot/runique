//! `migration up` 3: the status read again, once the database took the run.
use anyhow::Result;

use crate::migration::utils::migration_status::{MigrationFile, MigrationStatus, read_by_url};

/// The migrations that get the end of their application.
pub(super) struct ValidateUp {
    pub(super) to_finish: Vec<String>,
}

/// `migration up` 3: reads the status a second time, by the address the
/// crate was given, the master's connection being closed. Only a migration
/// the database applied whose files are not finished gets its end.
pub(super) async fn validate(url: &str, migrations_path: &str) -> Result<ValidateUp> {
    Ok(ValidateUp {
        to_finish: not_finished(read_by_url(url, migrations_path).await?),
    })
}

/// The `NotFinished` migrations of `files`, in the order of `lib.rs`: its
/// mark leaves a migration then, and not before.
fn not_finished(files: Vec<MigrationFile>) -> Vec<String> {
    files
        .into_iter()
        .filter_map(|file| match file.status {
            MigrationStatus::NotFinished => Some(file.name),
            MigrationStatus::NeverApplied
            | MigrationStatus::NotAppliedHere
            | MigrationStatus::Finished
            | MigrationStatus::Unknown => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::utils::migration_status::migration_files;

    #[test]
    fn only_a_migration_applied_and_not_finished_gets_its_end() {
        let files = migration_files(&[
            ("m1", MigrationStatus::Finished),
            ("m2", MigrationStatus::NotFinished),
            ("m3", MigrationStatus::NeverApplied),
            ("m4", MigrationStatus::NotAppliedHere),
            ("m5", MigrationStatus::Unknown),
            ("m6", MigrationStatus::NotFinished),
        ]);
        assert_eq!(not_finished(files), ["m2", "m6"]);
        assert!(not_finished(Vec::new()).is_empty());
    }

    #[cfg(feature = "sqlite")]
    mod read {
        use super::*;
        use crate::{
            atomic::tests::TempDir,
            migration::utils::migration_status::{database_recording, lib_declaring},
        };

        const FIRST: &str = "m20260101_000000_create_first_table";
        const SECOND: &str = "m20260102_000000_create_second_table";

        // The database is read by its address: the migration the database
        // applied whose file keeps the mark gets its end, the one applied and
        // finished, and the one never applied, don't.
        #[tokio::test]
        async fn only_what_the_database_applied_and_still_marked_gets_its_end() {
            let (project, base) = (TempDir::new(), TempDir::new());
            let path = lib_declaring(&project, &[FIRST, SECOND]);
            for name in [FIRST, SECOND] {
                std::fs::write(
                    format!("{path}/{name}.rs"),
                    format!("{}\n", crate::migration::WAIT_MIGRATION),
                )
                .unwrap();
            }
            let raw = format!("sqlite://{}?mode=rwc", base.join("base.sqlite").display());
            let url = crate::db::DatabaseConfig::from_url(raw)
                .unwrap()
                .build()
                .url;
            drop(database_recording(&url, &[FIRST]).await);

            let validated = validate(&url, &path).await.unwrap();

            assert_eq!(validated.to_finish, [FIRST]);
        }
    }
}
