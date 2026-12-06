use anyhow::Result;

use super::{MigrationFile, read};
use crate::utils::Refusal;

/// The status of every migration, read by the address the migration crate
/// was given: once the crate has run, the master's connection is closed.
pub(crate) async fn read_by_url(url: &str, migrations_path: &str) -> Result<Vec<MigrationFile>> {
    let db = sea_orm::Database::connect(url).await.map_err(|e| {
        anyhow::Error::new(Refusal::new(
            runique_i18n::keys::cli::master::error::DATABASE_UNREACHABLE,
            [e],
        ))
    })?;
    let read = read(&db, migrations_path).await;
    let _ = db.close().await;
    read
}

#[cfg(all(test, feature = "sqlite"))]
mod tests {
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

    /// The address of a SQLite file of `dir`, as the migration crate is given
    /// it (through the connection rule: it encodes a Windows path).
    fn url_of(dir: &TempDir) -> String {
        let raw = format!("sqlite://{}?mode=rwc", dir.join("base.sqlite").display());
        crate::db::DatabaseConfig::from_url(raw)
            .unwrap()
            .build()
            .url
    }

    // The database is reached by its address, and the status read as the
    // shared reading does, in the order of `lib.rs`.
    #[tokio::test]
    async fn the_status_is_read_by_the_address_of_the_database() {
        let (project, base) = (TempDir::new(), TempDir::new());
        let path = lib_declaring(&project, &[FIRST, SECOND]);
        let url = url_of(&base);
        drop(database_recording(&url, &[FIRST]).await);

        assert_eq!(
            read_by_url(&url, &path).await.unwrap(),
            migration_files(&[(FIRST, Finished), (SECOND, NotAppliedHere)])
        );
    }

    // Unlike the reading before the launch, one the database applied that
    // `lib.rs` doesn't name is only told `Unknown`: the run is over.
    #[tokio::test]
    async fn a_migration_lib_does_not_name_is_told_unknown_not_refused() {
        let (project, base) = (TempDir::new(), TempDir::new());
        let path = lib_declaring(&project, &[FIRST]);
        let url = url_of(&base);
        drop(database_recording(&url, &[FIRST, GONE]).await);

        assert_eq!(
            read_by_url(&url, &path).await.unwrap(),
            migration_files(&[(FIRST, Finished), (GONE, Unknown)])
        );
    }

    // An address nothing answers to: the reason is the unreachable database.
    #[tokio::test]
    async fn an_address_nothing_answers_to_is_refused_as_unreachable() {
        let (project, base) = (TempDir::new(), TempDir::new());
        let path = lib_declaring(&project, &[FIRST]);
        let url = format!("sqlite://{}/nowhere/base.sqlite", base.path().display());

        let error = read_by_url(&url, &path).await.unwrap_err();

        assert_eq!(
            error.downcast_ref::<Refusal>().map(|refusal| refusal.key),
            Some(runique_i18n::keys::cli::master::error::DATABASE_UNREACHABLE)
        );
    }
}
