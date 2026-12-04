use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use super::postgres::drop_if_unused;
use crate::migration::{runtime::engine::enum_storage, types::EnumStorage};

/// Drops the enum type `name` once no column uses it any more. Only
/// PostgreSQL has such types: elsewhere an enum column is plain text and
/// there is nothing to drop.
pub async fn execute(manager: &SchemaManager<'_>, name: &str) -> Result<(), DbErr> {
    match enum_storage(manager)? {
        EnumStorage::Database => drop_if_unused(manager, name).await,
        EnumStorage::Text => Ok(()),
    }
}
