use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Index, Query, SelectStatement};

/// Drops the unique indexes on `column` alone: MySQL keeps a unique
/// constraint as an index.
///
/// InnoDB refuses to drop the last index a foreign key relies on (error
/// 1553): a column that holds one is given a plain index first, under the
/// name Runique gives the index of a foreign key.
pub(super) async fn drop_indexes(
    manager: &SchemaManager<'_>,
    table: &str,
    column: &str,
) -> Result<(), DbErr> {
    let names = unique_indexes(manager, table, column).await?;
    if names.is_empty() {
        return Ok(());
    }
    if holds_key(manager, table, column).await?
        && !indexed_otherwise(manager, table, column, &names).await?
    {
        manager
            .create_index(
                Index::create()
                    .name(format!("idx_{table}_{column}"))
                    .table(Alias::new(table))
                    .col(Alias::new(column))
                    .to_owned(),
            )
            .await?;
    }
    for name in names {
        manager
            .drop_index(Index::drop().name(name).table(Alias::new(table)).to_owned())
            .await?;
    }
    Ok(())
}

/// What `information_schema` holds in `view` about `table`, in the current
/// database.
fn about(view: &str, table: &str) -> SelectStatement {
    Query::select()
        .from((Alias::new("information_schema"), Alias::new(view)))
        .and_where(Expr::col(Alias::new("TABLE_SCHEMA")).eq(Expr::cust("DATABASE()")))
        .and_where(Expr::col(Alias::new("TABLE_NAME")).eq(table))
        .to_owned()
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

/// Whether `column` holds a foreign key.
async fn holds_key(manager: &SchemaManager<'_>, table: &str, column: &str) -> Result<bool, DbErr> {
    let key = manager
        .get_connection()
        .query_one(
            about("KEY_COLUMN_USAGE", table)
                .expr(Expr::val(1))
                .and_where(Expr::col(Alias::new("COLUMN_NAME")).eq(column))
                .and_where(Expr::col(Alias::new("REFERENCED_TABLE_NAME")).is_not_null())
                .limit(1),
        )
        .await?;
    Ok(key.is_some())
}

/// Whether an index that isn't in `dropped` starts with `column`: a foreign
/// key can rely on it.
async fn indexed_otherwise(
    manager: &SchemaManager<'_>,
    table: &str,
    column: &str,
    dropped: &[String],
) -> Result<bool, DbErr> {
    let index = manager
        .get_connection()
        .query_one(
            about("STATISTICS", table)
                .expr(Expr::val(1))
                .and_where(Expr::col(Alias::new("COLUMN_NAME")).eq(column))
                .and_where(Expr::col(Alias::new("SEQ_IN_INDEX")).eq(1))
                .and_where(
                    Expr::col(Alias::new("INDEX_NAME"))
                        .is_not_in(dropped.iter().map(String::as_str)),
                )
                .limit(1),
        )
        .await?;
    Ok(index.is_some())
}
