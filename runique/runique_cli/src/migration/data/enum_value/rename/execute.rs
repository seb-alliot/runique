use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use super::{postgres::rename_in_type, text::rename_in_rows};
use crate::migration::{runtime::engine::enum_storage, types::EnumStorage};

/// Renames the value `from` of the enum `name` to `to`, once for the enum
/// whatever the number of columns that use it. `places` are those columns,
/// as (table, column), named as they are when the migration runs.
///
/// Under PostgreSQL the value is renamed in the type, which every column
/// shares: the places are not touched. Under MySQL and SQLite the enum is
/// text in each column: the rows of each place that hold `from` get `to`.
pub async fn execute(
    manager: &SchemaManager<'_>,
    name: &str,
    from: &str,
    to: &str,
    places: &[(&str, &str)],
) -> Result<(), DbErr> {
    match enum_storage(manager)? {
        EnumStorage::Database => rename_in_type(manager, name, from, to).await,
        EnumStorage::Text => rename_in_rows(manager, places, from, to).await,
    }
}
