use anyhow::Result;
use sea_orm::DatabaseConnection;

use super::{MigrationFile, read, refuse_unknown};

/// The status of every migration, a migration the database applied that
/// `lib.rs` doesn't name stopping the command: read before the crate is
/// launched, so that nothing is touched on the database of another project.
pub(crate) async fn read_known(
    db: &DatabaseConnection,
    migrations_path: &str,
) -> Result<Vec<MigrationFile>> {
    let migrations = read(db, migrations_path).await?;
    refuse_unknown(&migrations)?;
    Ok(migrations)
}

#[cfg(all(test, feature = "sqlite"))]
mod tests {
    use runique_i18n::tf;

    use super::*;
    use crate::{
        atomic::tests::TempDir,
        migration::utils::migration_status::{
            MigrationStatus::*, database_recording, lib_declaring, migration_files,
        },
    };

    const FIRST: &str = "m20260101_000000_create_first_table";
    const SECOND: &str = "m20260102_000000_create_second_table";
    const GONE: &str = "m20260103_000000_create_gone_table";

    // What the database applied and `lib.rs` names: read, in the order of
    // `lib.rs`, whether the database holds it or not.
    #[tokio::test]
    async fn the_migrations_lib_names_are_read_with_their_status() {
        let dir = TempDir::new();
        let path = lib_declaring(&dir, &[FIRST, SECOND]);
        let db = database_recording("sqlite::memory:", &[FIRST]).await;

        assert_eq!(
            read_known(&db, &path).await.unwrap(),
            migration_files(&[(FIRST, Finished), (SECOND, NotAppliedHere)])
        );
    }

    // One the database applied that `lib.rs` doesn't name stops the read,
    // naming it; the ones `lib.rs` names beside it don't.
    #[tokio::test]
    async fn a_migration_the_database_applied_and_lib_does_not_name_is_refused() {
        let dir = TempDir::new();
        let path = lib_declaring(&dir, &[FIRST]);
        let db = database_recording("sqlite::memory:", &[FIRST, GONE]).await;

        assert_eq!(
            read_known(&db, &path).await.unwrap_err().to_string(),
            tf(
                runique_i18n::keys::cli::makemigrations::error::APPLIED_UNKNOWN,
                &[GONE]
            )
        );
    }

    // A project without a migration, on a database with none: nothing to
    // read, nothing refused.
    #[tokio::test]
    async fn nothing_applied_and_nothing_declared_reads_nothing() {
        let dir = TempDir::new();
        let path = lib_declaring(&dir, &[]);
        let db = database_recording("sqlite::memory:", &[]).await;

        assert!(read_known(&db, &path).await.unwrap().is_empty());
    }
}
