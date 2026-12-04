use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use super::refused;
use crate::migration::{runtime::engine::key_support, types::KeySupport};

/// Called first by a migration that adds or removes a foreign key on an
/// existing table, before it changes anything: an engine that can't do it
/// stops the migration while the table is still as it was.
pub fn key_changes_supported(manager: &SchemaManager<'_>, table: &str) -> Result<(), DbErr> {
    match key_support(manager)? {
        KeySupport::InPlace => Ok(()),
        KeySupport::Refused => refused(table),
    }
}
