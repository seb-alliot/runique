use sea_orm::{DbBackend, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::ForeignKeyCreateStatement;

use crate::migration::{
    data::key::{add_in_place, drop_in_place},
    runtime::engine::{backend, unsupported},
};

/// Gives the foreign key `old_name` of `table` the name of `key`, which says
/// the same thing: after a table rename, the name still holds the former
/// table; the model may also name it otherwise. PostgreSQL and MySQL have no
/// statement that renames a key, it is removed and added again. Under SQLite
/// a key follows its table by itself and is never found by its name: nothing
/// to do.
pub async fn execute(
    manager: &SchemaManager<'_>,
    table: &str,
    old_name: &str,
    key: ForeignKeyCreateStatement,
) -> Result<(), DbErr> {
    match backend(manager) {
        DbBackend::Postgres | DbBackend::MySql => {
            drop_in_place(manager, table, old_name).await?;
            add_in_place(manager, key).await
        }
        DbBackend::Sqlite => Ok(()),
        other => Err(unsupported(other)),
    }
}
