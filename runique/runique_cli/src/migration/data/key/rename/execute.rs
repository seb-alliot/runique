use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;
use sea_query::ForeignKeyCreateStatement;

use crate::migration::{
    data::key::{add_in_place, drop_in_place},
    runtime::engine::key_support,
    types::KeySupport,
};

/// Gives the foreign key `old_name` of `table` the name of `key`, which says
/// the same thing: after a table rename, the name still holds the former
/// table. PostgreSQL and MySQL have no statement that renames a key, it is
/// removed and added again. Under SQLite a key follows its table by itself
/// and its name is never used to reach it: nothing to do.
pub async fn execute(
    manager: &SchemaManager<'_>,
    table: &str,
    old_name: &str,
    key: ForeignKeyCreateStatement,
) -> Result<(), DbErr> {
    match key_support(manager)? {
        KeySupport::InPlace => {
            drop_in_place(manager, table, old_name).await?;
            add_in_place(manager, key).await
        }
        // Not a refusal here: the key was never changed, there is nothing to rename.
        KeySupport::Refused => Ok(()),
    }
}
