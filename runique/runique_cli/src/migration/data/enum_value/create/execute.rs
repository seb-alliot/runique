use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use super::postgres::add_to_type;
use crate::migration::{runtime::engine::enum_storage, types::EnumStorage};

/// Adds `value` to the enum `name`, unless it has it already. Under
/// PostgreSQL the type is replaced by one that has the value, and every
/// column of the type follows: the value can be used at once, in the same
/// transaction. The tables that use the enum are locked until it ends.
/// Elsewhere the column is text and takes the value as it is.
pub async fn execute(manager: &SchemaManager<'_>, name: &str, value: &str) -> Result<(), DbErr> {
    match enum_storage(manager)? {
        EnumStorage::Database => add_to_type(manager, name, value).await,
        EnumStorage::Text => Ok(()),
    }
}
