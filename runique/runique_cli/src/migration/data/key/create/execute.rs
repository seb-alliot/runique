use sea_orm::{DbBackend, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::ForeignKeyCreateStatement;

use crate::migration::{
    data::{key::add_in_place, table::rebuild},
    runtime::engine::{backend, unsupported},
};

/// Adds the foreign key `key` to the existing table `table`. SQLite has no
/// statement for it: the table is rebuilt with the key.
pub async fn execute(
    manager: &SchemaManager<'_>,
    table: &str,
    key: ForeignKeyCreateStatement,
) -> Result<(), DbErr> {
    match backend(manager) {
        DbBackend::Postgres | DbBackend::MySql => add_in_place(manager, key).await,
        DbBackend::Sqlite => rebuild::remake(manager, table, rebuild::Change::WithKey(key)).await,
        other => Err(unsupported(other)),
    }
}
