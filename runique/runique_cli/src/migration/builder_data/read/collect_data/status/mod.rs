//! Read 1.2: the status of each migration, by the shared reading
//! (`migration_status`), and the extended framework tables the database
//! doesn't have yet.
use anyhow::Result;
use sea_orm::DatabaseConnection;
use sea_orm_migration::SchemaManager;

use super::CollectModels;
use crate::migration::utils::migration_status::{self, MigrationFile};

pub(in crate::migration::builder_data::read) struct CollectStatus {
    pub(in crate::migration::builder_data::read) declared: CollectModels,
    pub(in crate::migration::builder_data::read) migrations: Vec<MigrationFile>,
    /// The extended framework tables this database doesn't have yet.
    pub(in crate::migration::builder_data::read) tables_to_come: Vec<String>,
}

impl CollectModels {
    /// Reads `lib.rs`, `seaql_migrations` and the mark of each file, once,
    /// then asks the database for each extended table.
    pub(in crate::migration::builder_data::read) async fn collect_status(
        self,
        db: &DatabaseConnection,
        migrations_path: &str,
    ) -> Result<CollectStatus> {
        let migrations = migration_status::read(db, migrations_path).await?;
        let manager = SchemaManager::new(db);
        let mut tables_to_come = Vec::new();
        for block in &self.extensions {
            let table = &block.table_name;
            if !tables_to_come.contains(table) && !manager.has_table(table).await? {
                tables_to_come.push(table.clone());
            }
        }
        Ok(CollectStatus {
            declared: self,
            migrations,
            tables_to_come,
        })
    }
}
