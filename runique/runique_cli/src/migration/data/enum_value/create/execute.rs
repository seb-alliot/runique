use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use super::postgres::add_to_type;
use crate::migration::{runtime::engine::enum_storage, types::EnumStorage};

/// Adds `value` to the enum `name`, unless it has it already. Under
/// PostgreSQL the type has to learn the value; elsewhere the column is text
/// and takes it as it is.
pub async fn execute(manager: &SchemaManager<'_>, name: &str, value: &str) -> Result<(), DbErr> {
    match enum_storage(manager)? {
        EnumStorage::Database => add_to_type(manager, name, value).await,
        EnumStorage::Text => Ok(()),
    }
}
