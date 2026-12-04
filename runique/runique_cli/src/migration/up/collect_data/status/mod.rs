//! `migration up` 1.3: the status of every migration, before the database
//! is touched.
use anyhow::Result;

use crate::{
    master::Connection,
    migration::utils::migration_status::{self, MigrationFile, MigrationStatus, refuse_unknown},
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
    let migrations = migration_status::read(&connection.db, migrations_path).await?;
    refuse_unknown(&migrations)?;
    Ok(CollectStatus { migrations })
}
