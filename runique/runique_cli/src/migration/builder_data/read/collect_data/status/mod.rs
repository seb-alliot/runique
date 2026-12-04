//! Read 1.2: the status of each migration, by the shared reading
//! (`migration_status`).
use anyhow::Result;
use sea_orm::DatabaseConnection;

use super::CollectModels;
use crate::migration::utils::migration_status::{self, MigrationFile};

pub(in crate::migration::builder_data::read) struct CollectStatus {
    pub(in crate::migration::builder_data::read) declared: CollectModels,
    pub(in crate::migration::builder_data::read) migrations: Vec<MigrationFile>,
}

impl CollectModels {
    /// Reads `lib.rs`, `seaql_migrations` and the mark of each file, once.
    pub(in crate::migration::builder_data::read) async fn collect_status(
        self,
        db: &DatabaseConnection,
        migrations_path: &str,
    ) -> Result<CollectStatus> {
        let migrations = migration_status::read(db, migrations_path).await?;
        Ok(CollectStatus {
            declared: self,
            migrations,
        })
    }
}
