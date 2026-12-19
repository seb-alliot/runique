use runique_i18n::{keys::cli::migrate::error, tf};
use sea_orm::{DbBackend, DbErr};
use sea_orm_migration::SchemaManager;

use crate::migration::{
    data::key::drop_in_place,
    runtime::engine::{backend, unsupported},
};

/// Removes the foreign key `name` of the existing table `table`, as the
/// migrations generated before `remove_foreign_key` ask for it. SQLite keeps
/// no name of a key: nothing there says which one it is.
pub async fn by_name(manager: &SchemaManager<'_>, table: &str, name: &str) -> Result<(), DbErr> {
    match backend(manager) {
        DbBackend::Postgres | DbBackend::MySql => drop_in_place(manager, table, name).await,
        DbBackend::Sqlite => Err(DbErr::Custom(tf(error::SQLITE_KEY_NAME, &[table, name]))),
        other => Err(unsupported(other)),
    }
}
