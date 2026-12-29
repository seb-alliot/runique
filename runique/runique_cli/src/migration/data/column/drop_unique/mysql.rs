use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Index};

use crate::migration::utils::database::mysql_indexes::{about, lend_one_to_the_key};

/// Drops the unique indexes on `column` alone: MySQL keeps a unique
/// constraint as an index.
///
/// InnoDB refuses to drop the last index a foreign key relies on (error
/// 1553): the key is lent one first.
pub(super) async fn drop_indexes(
    manager: &SchemaManager<'_>,
    table: &str,
    column: &str,
) -> Result<(), DbErr> {
    let names = unique_indexes(manager, table, column).await?;
    if names.is_empty() {
        return Ok(());
    }
    lend_one_to_the_key(manager, table, column, &names).await?;
    for name in names {
        manager
            .drop_index(Index::drop().name(name).table(Alias::new(table)).to_owned())
            .await?;
    }
    Ok(())
}

/// The names of the unique indexes on `column` alone, but the primary key
/// and the index of a `unique_together` on this one column, which MySQL
/// doesn't tell from the others: its name does.
async fn unique_indexes(
    manager: &SchemaManager<'_>,
    table: &str,
    column: &str,
) -> Result<Vec<String>, DbErr> {
    let declared = format!("{table}_{column}_uniq");
    manager
        .get_connection()
        .query_all(
            about("STATISTICS", table)
                .column(Alias::new("INDEX_NAME"))
                .and_where(Expr::col(Alias::new("NON_UNIQUE")).eq(0))
                .and_where(
                    Expr::col(Alias::new("INDEX_NAME")).is_not_in(["PRIMARY", declared.as_str()]),
                )
                .group_by_col(Alias::new("INDEX_NAME"))
                .and_having(Expr::col(Alias::new("SEQ_IN_INDEX")).count().eq(1i64))
                .and_having(Expr::col(Alias::new("COLUMN_NAME")).max().eq(column)),
        )
        .await?
        .iter()
        .map(|row| row.try_get_by_index(0))
        .collect()
}
