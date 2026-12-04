use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use crate::migration::{
    data::key::{drop_in_place, refused},
    runtime::engine::key_support,
    types::KeySupport,
};

/// Removes the foreign key `name` of the existing table `table`.
pub async fn execute(manager: &SchemaManager<'_>, table: &str, name: &str) -> Result<(), DbErr> {
    match key_support(manager)? {
        KeySupport::InPlace => drop_in_place(manager, table, name).await,
        KeySupport::Refused => refused(table),
    }
}
