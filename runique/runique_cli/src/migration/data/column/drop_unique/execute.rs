use sea_orm::{DbBackend, DbErr};
use sea_orm_migration::SchemaManager;

use super::{mysql, postgres};
use crate::migration::runtime::engine::{backend, unsupported};

/// Takes away the uniqueness of the column `column` of `table`: every unique
/// constraint on this column alone, whatever its name. The engine names them
/// itself, and they keep that name when the column is renamed. A uniqueness
/// over several columns stays, and so does a `unique_together`.
///
/// Nothing under SQLite, where the uniqueness is part of the column: it goes
/// with the table rebuilt (`rebuild_table`).
pub async fn execute(manager: &SchemaManager<'_>, table: &str, column: &str) -> Result<(), DbErr> {
    match backend(manager) {
        DbBackend::Postgres => postgres::drop_constraints(manager, table, column).await,
        DbBackend::MySql => mysql::drop_indexes(manager, table, column).await,
        DbBackend::Sqlite => Ok(()),
        other => Err(unsupported(other)),
    }
}
