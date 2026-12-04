use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;
use sea_query::ForeignKeyCreateStatement;

use crate::migration::{
    data::key::{add_in_place, refused},
    runtime::engine::key_support,
    types::KeySupport,
};

/// Adds the foreign key `key` to the existing table `table`.
pub async fn execute(
    manager: &SchemaManager<'_>,
    table: &str,
    key: ForeignKeyCreateStatement,
) -> Result<(), DbErr> {
    match key_support(manager)? {
        KeySupport::InPlace => add_in_place(manager, key).await,
        KeySupport::Refused => refused(table),
    }
}
