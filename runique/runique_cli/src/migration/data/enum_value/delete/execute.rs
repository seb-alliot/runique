use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use super::{postgres::merge_in_type, rows::merge_rows};
use crate::migration::{runtime::engine::enum_storage, types::EnumStorage};

/// Takes the value `from` out of the enum `name`, its rows taking `to`, a
/// value the enum already has. `places` are the columns that use the enum,
/// as (table, column), named as they are when the migration runs.
///
/// Under PostgreSQL the type itself loses the value, and every column of the
/// type follows: the places are not read. Under MySQL and SQLite the enum is
/// text in each column: the rows of each place are written.
///
/// Once done, nothing tells the rows that held `from` from those that
/// already held `to`.
pub async fn execute(
    manager: &SchemaManager<'_>,
    name: &str,
    from: &str,
    to: &str,
    places: &[(&str, &str)],
) -> Result<(), DbErr> {
    match enum_storage(manager)? {
        EnumStorage::Database => merge_in_type(manager, name, from, Some(to)).await,
        EnumStorage::Text => {
            for (table, column) in places {
                merge_rows(manager, name, (*table, *column), from, to).await?;
            }
            Ok(())
        }
    }
}
