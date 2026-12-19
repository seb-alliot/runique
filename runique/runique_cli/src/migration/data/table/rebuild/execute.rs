use sea_orm::{DbBackend, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::ColumnDef;

use super::{Change, remake};
use crate::migration::runtime::engine::backend;

/// Under SQLite, gives the columns `columns` of the existing table `table`
/// the definition they are given here, by rebuilding the table (`remake`);
/// nothing on the other engines, which change a column in place.
pub async fn execute(
    manager: &SchemaManager<'_>,
    table: &str,
    columns: Vec<ColumnDef>,
) -> Result<(), DbErr> {
    if columns.is_empty() || backend(manager) != DbBackend::Sqlite {
        return Ok(());
    }
    remake(manager, table, Change::Columns(columns)).await
}
