use sea_orm::{DbBackend, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::ForeignKeyCreateStatement;

use crate::migration::{
    data::{key::drop_in_place, table::rebuild},
    runtime::engine::{backend, unsupported},
};

/// Removes the foreign key `key` of the existing table `table`. PostgreSQL
/// and MySQL reach it by its name; SQLite keeps none, there the table is
/// rebuilt without the key that starts from the same column.
pub async fn execute(
    manager: &SchemaManager<'_>,
    table: &str,
    key: ForeignKeyCreateStatement,
) -> Result<(), DbErr> {
    match backend(manager) {
        DbBackend::Postgres | DbBackend::MySql => {
            let name = key.get_foreign_key().get_name().unwrap_or_default();
            drop_in_place(manager, table, name).await
        }
        DbBackend::Sqlite => {
            rebuild::remake(manager, table, rebuild::Change::WithoutKey(key)).await
        }
        other => Err(unsupported(other)),
    }
}
