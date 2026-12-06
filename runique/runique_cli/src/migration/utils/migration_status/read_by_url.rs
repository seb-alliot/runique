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
