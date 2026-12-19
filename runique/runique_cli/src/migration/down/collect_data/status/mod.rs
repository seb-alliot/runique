//! `migration down` 1.3: the migrations to roll back, and their status.
use anyhow::Result;

use crate::{
    master::Connection,
    migration::utils::migration_status::{MigrationFile, MigrationStatus, read_known},
};

/// The migrations to roll back, the most recent first, each with its status.
pub(in crate::migration::down) struct CollectStatus {
    pub(in crate::migration::down) to_undo: Vec<MigrationFile>,
}

impl CollectStatus {
    /// How many of them the database applied: the `down` of SeaORM counts
    /// only those, from the end of `lib.rs`.
    pub(in crate::migration::down) fn applied(&self) -> u32 {
        self.applied_files().count() as u32
    }

    /// Those migrations, the most recent first.
    pub(in crate::migration::down) fn applied_files(&self) -> impl Iterator<Item = &MigrationFile> {
        self.to_undo.iter().filter(|file| match file.status {
            MigrationStatus::NotFinished | MigrationStatus::Finished => true,
            MigrationStatus::NeverApplied
            | MigrationStatus::NotAppliedHere
            | MigrationStatus::Unknown => false,
        })
    }
}

/// `migration down` 1.3: reads the status of every migration (the shared
/// reading), then keeps the last `count` of `lib.rs`, whatever their status.
/// The framework's own are never among them: they are no module of `lib.rs`.
pub(in crate::migration::down) async fn status(
    connection: &Connection,
    migrations_path: &str,
    count: u32,
) -> Result<CollectStatus> {
    let migrations = read_known(&connection.db, migrations_path).await?;
    Ok(CollectStatus {
        to_undo: migrations.into_iter().rev().take(count as usize).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::utils::migration_status::migration_files;

    // Only what the database applied is handed to SeaORM: a migration never
    // applied, or applied elsewhere, is rolled back by its files alone.
    #[test]
    fn only_what_the_database_applied_is_counted() {
        let status = CollectStatus {
            to_undo: migration_files(&[
                ("m4", MigrationStatus::NeverApplied),
                ("m3", MigrationStatus::NotFinished),
                ("m2", MigrationStatus::NotAppliedHere),
                ("m1", MigrationStatus::Finished),
            ]),
        };
        assert_eq!(status.applied(), 2);
        assert_eq!(
            CollectStatus {
                to_undo: Vec::new()
            }
            .applied(),
            0
        );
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
        const THIRD: &str = "m20260103_000000_create_third_table";

        async fn connection(applied: &[&str]) -> Connection {
            Connection {
                db: database_recording("sqlite::memory:", applied).await,
                url: String::new(),
            }
        }

        fn names(status: &CollectStatus) -> Vec<&str> {
            status
                .to_undo
                .iter()
                .map(|file| file.name.as_str())
                .collect()
        }

        // The last `count` of `lib.rs`, the most recent first, whatever
        // their status: the one never applied is among them.
        #[tokio::test]
        async fn the_last_migrations_of_lib_come_most_recent_first() {
            let dir = TempDir::new();
            let path = lib_declaring(&dir, &[FIRST, SECOND, THIRD]);
            let connection = connection(&[FIRST, SECOND]).await;

            let two = status(&connection, &path, 2).await.unwrap();
            assert_eq!(names(&two), [THIRD, SECOND]);
            assert_eq!(two.applied(), 1);

            let one = status(&connection, &path, 1).await.unwrap();
            assert_eq!(names(&one), [THIRD]);
            assert_eq!(one.applied(), 0);
        }

        // Asking for more than `lib.rs` holds takes them all; asking for
        // none takes none.
        #[tokio::test]
        async fn more_than_lib_holds_takes_all_and_none_takes_none() {
            let dir = TempDir::new();
            let path = lib_declaring(&dir, &[FIRST, SECOND]);
            let connection = connection(&[FIRST, SECOND]).await;

            let all = status(&connection, &path, u32::MAX).await.unwrap();
            assert_eq!(names(&all), [SECOND, FIRST]);
            assert_eq!(all.applied(), 2);

            let exact = status(&connection, &path, 2).await.unwrap();
            assert_eq!(names(&exact), [SECOND, FIRST]);

            let none = status(&connection, &path, 0).await.unwrap();
            assert!(none.to_undo.is_empty());
            assert_eq!(none.applied(), 0);
        }

        // A migration the database applied that `lib.rs` doesn't name stops
        // the command before anything is rolled back.
        #[tokio::test]
        async fn a_migration_lib_does_not_name_stops_the_read() {
            let dir = TempDir::new();
            let path = lib_declaring(&dir, &[FIRST]);
            let connection = connection(&[FIRST, THIRD]).await;

            assert_eq!(
                status(&connection, &path, 1)
                    .await
                    .err()
                    .map(|error| error.to_string()),
                Some(tf(
                    runique_i18n::keys::cli::makemigrations::error::APPLIED_UNKNOWN,
                    &[THIRD]
                ))
            );
        }
    }
}
