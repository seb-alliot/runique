use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use super::postgres::rename_in_place;
use crate::migration::{runtime::engine::enum_storage, types::EnumStorage};

/// Gives the enum `from` the name `to`. Under PostgreSQL its type is renamed
/// in place: every column that uses it follows, their rows untouched.
/// Elsewhere an enum column is plain text and no object carries the name.
pub async fn execute(manager: &SchemaManager<'_>, from: &str, to: &str) -> Result<(), DbErr> {
    match enum_storage(manager)? {
        EnumStorage::Database => rename_in_place(manager, from, to).await,
        EnumStorage::Text => Ok(()),
    }
}
