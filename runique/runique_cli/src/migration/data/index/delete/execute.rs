use sea_orm::{DbBackend, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Index};

use crate::migration::{
    runtime::engine::backend,
    utils::database::mysql_indexes::{columns_of, lend_one_to_the_key},
};

/// Drops the index `name` of `table`.
///
/// MySQL refuses to drop the last index a foreign key relies on (error
/// 1553): the key is lent one first. The index may also
/// not be there: the migrations generated before Runique created every index
/// under MySQL left the one of a foreign key to InnoDB.
pub async fn execute(manager: &SchemaManager<'_>, table: &str, name: &str) -> Result<(), DbErr> {
    if backend(manager) == DbBackend::MySql {
        let columns = columns_of(manager, table, name).await?;
        let Some(first) = columns.first() else {
            return Ok(());
        };
        lend_one_to_the_key(manager, table, first, &[name.to_string()]).await?;
    }
    manager
        .drop_index(Index::drop().name(name).table(Alias::new(table)).to_owned())
        .await
}
