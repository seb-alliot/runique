//! `migration up` 1.3: the status of every migration, before the database
//! is touched.
use anyhow::Result;

use crate::{
    master::Connection,
    migration::utils::migration_status::{MigrationFile, MigrationStatus, read_known},
};

/// The status of every migration of the project, before the database is
/// touched.
pub(in crate::migration::up) struct CollectStatus {
    pub(in crate::migration::up) migrations: Vec<MigrationFile>,
}

impl CollectStatus {
    /// The migrations the database applied whose files are not finished:
    /// applied before this run.
    pub(in crate::migration::up) fn not_finished(&self) -> Vec<String> {
        self.migrations
            .iter()
            .filter(|file| file.status == MigrationStatus::NotFinished)
            .map(|file| file.name.clone())
            .collect()
    }
}

/// `migration up` 1.3: reads the status of every migration (the shared
/// reading). A migration the database applied that `lib.rs` doesn't name
/// stops the command here, before the crate is launched. SeaORM finds on
/// its own the ones to apply.
pub(in crate::migration::up) async fn status(
    connection: &Connection,
    migrations_path: &str,
) -> Result<CollectStatus> {
    Ok(CollectStatus {
        migrations: read_known(&connection.db, migrations_path).await?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::utils::migration_status::{MigrationStatus::*, migration_files};

    // Only the migrations the database applied whose files are not finished,
    // in the order of the project: no other status is taken, none is left.
    #[test]
    fn only_the_migrations_applied_and_not_finished_are_listed() {
        let status = |files: &[(&str, MigrationStatus)]| CollectStatus {
            migrations: migration_files(files),
        };

        assert_eq!(
            status(&[
                ("a", NeverApplied),
                ("b", NotFinished),
                ("c", Finished),
                ("d", NotAppliedHere),
                ("e", NotFinished),
                ("f", Unknown),
            ])
            .not_finished(),
            ["b", "e"]
        );
        assert!(
            status(&[("a", NeverApplied), ("c", Finished)])
                .not_finished()
                .is_empty()
        );
        assert!(status(&[]).not_finished().is_empty());
    }

    #[cfg(feature = "sqlite")]
    mod read {
        use runique_i18n::tf;

        use super::*;
        use crate::{
            atomic::tests::TempDir,
            migration::utils::migration_status::{database_recording, lib_declaring},
        };

        const FIRST: &str = "m20260101_000000_create_first_table";
        const SECOND: &str = "m20260102_000000_create_second_table";
        const GONE: &str = "m20260103_000000_create_gone_table";

        async fn connection(applied: &[&str]) -> Connection {
            Connection {
                db: database_recording("sqlite::memory:", applied).await,
                url: String::new(),
            }
        }

        // Every migration of `lib.rs`, in its order, with its status.
        #[tokio::test]
        async fn every_migration_of_lib_is_read_with_its_status() {
            let dir = TempDir::new();
            let path = lib_declaring(&dir, &[FIRST, SECOND]);

            let read = status(&connection(&[FIRST]).await, &path).await.unwrap();

            assert_eq!(
                read.migrations,
                migration_files(&[(FIRST, Finished), (SECOND, NotAppliedHere)])
            );
            assert!(read.not_finished().is_empty());
        }

        // One the database applied that `lib.rs` doesn't name stops the
        // command, before the crate is launched.
        #[tokio::test]
        async fn a_migration_lib_does_not_name_stops_the_command() {
            let dir = TempDir::new();
            let path = lib_declaring(&dir, &[FIRST]);

            let refused = status(&connection(&[FIRST, GONE]).await, &path).await;

            assert_eq!(
                refused.err().map(|error| error.to_string()),
                Some(tf(
                    runique_i18n::keys::cli::makemigrations::error::APPLIED_UNKNOWN,
                    &[GONE]
                ))
            );
        }
    }
}
