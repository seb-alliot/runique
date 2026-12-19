use sea_orm::{DbBackend, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Table};

use crate::migration::{data::table::rebuild, runtime::engine::backend};

/// Drops the column `column` of `table`. SQLite drops no column that is
/// unique or holds a key: there, the table is rebuilt without it.
pub async fn execute(manager: &SchemaManager<'_>, table: &str, column: &str) -> Result<(), DbErr> {
    if backend(manager) == DbBackend::Sqlite
        && rebuild::holds_in_place(manager, table, column).await?
    {
        let change = rebuild::Change::WithoutColumn(column.to_string());
        return rebuild::remake(manager, table, change).await;
    }
    manager
        .alter_table(
            Table::alter()
                .table(Alias::new(table))
                .drop_column(Alias::new(column))
                .to_owned(),
        )
        .await
}
