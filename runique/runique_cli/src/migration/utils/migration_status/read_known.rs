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
