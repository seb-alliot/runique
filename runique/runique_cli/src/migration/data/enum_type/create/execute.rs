use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use super::postgres::create_if_missing;
use crate::migration::{runtime::engine::enum_storage, types::EnumStorage};

/// Creates the enum `name` with `values`, unless it exists already. Only
/// PostgreSQL keeps an enum as an object of its own: elsewhere an enum
/// column is plain text and there is nothing to create.
pub async fn execute(
    manager: &SchemaManager<'_>,
    name: &str,
    values: &[&str],
) -> Result<(), DbErr> {
    match enum_storage(manager)? {
        EnumStorage::Database => create_if_missing(manager, name, values).await,
        EnumStorage::Text => Ok(()),
    }
}
