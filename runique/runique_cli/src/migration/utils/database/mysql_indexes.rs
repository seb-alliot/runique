//! The indexes of a table under MySQL, read in `information_schema`, and the
//! one InnoDB asks for on the column of each foreign key.
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Index, Order, Query, SelectStatement};

/// What `information_schema` holds in `view` about `table`, in the current
/// database.
pub(crate) fn about(view: &str, table: &str) -> SelectStatement {
    Query::select()
        .from((Alias::new("information_schema"), Alias::new(view)))
        .and_where(Expr::col(Alias::new("TABLE_SCHEMA")).eq(Expr::cust("DATABASE()")))
        .and_where(Expr::col(Alias::new("TABLE_NAME")).eq(table))
        .to_owned()
}

/// The columns of the index `name`, in order; none when there is no such
/// index.
pub(crate) async fn columns_of(
    manager: &SchemaManager<'_>,
    table: &str,
    name: &str,
) -> Result<Vec<String>, DbErr> {
    manager
        .get_connection()
        .query_all(
            about("STATISTICS", table)
                .column(Alias::new("COLUMN_NAME"))
                .and_where(Expr::col(Alias::new("INDEX_NAME")).eq(name))
                .order_by(Alias::new("SEQ_IN_INDEX"), Order::Asc),
        )
        .await?
        .iter()
        .map(|row| row.try_get_by_index(0))
        .collect()
}

/// What ends the name of an index lent to a foreign key.
const LENT: &str = "_lent";

/// Before the indexes `dropped` go: when `column` holds a foreign key and no
/// other index starts with it, lends it one. The index that replaces those
/// dropped comes later in the run, which takes the lent one back at its end
/// (`take_back_lent_indexes`).
pub(crate) async fn lend_one_to_the_key(
    manager: &SchemaManager<'_>,
    table: &str,
    column: &str,
    dropped: &[String],
) -> Result<(), DbErr> {
    if !holds_key(manager, table, column).await?
        || indexed_otherwise(manager, table, column, dropped).await?
    {
        return Ok(());
    }
    manager
        .create_index(
            Index::create()
                .name(format!("{table}_{column}{LENT}"))
                .table(Alias::new(table))
                .col(Alias::new(column))
                .to_owned(),
        )
        .await
}

/// Drops the indexes lent to the foreign keys of the database, those a key
/// still has no other index for aside. The name of a lent index tells its
/// column and not its table, which may have been renamed since.
pub(crate) async fn take_back_lent_indexes(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let lent = manager
        .get_connection()
        .query_all(
            Query::select()
                .columns(["TABLE_NAME", "INDEX_NAME", "COLUMN_NAME"].map(Alias::new))
                .from((Alias::new("information_schema"), Alias::new("STATISTICS")))
                .and_where(Expr::col(Alias::new("TABLE_SCHEMA")).eq(Expr::cust("DATABASE()")))
                .and_where(Expr::col(Alias::new("NON_UNIQUE")).eq(1))
                .and_where(Expr::col(Alias::new("INDEX_NAME")).like(format!("%{LENT}"))),
        )
        .await?;
    for index in lent {
        let table: String = index.try_get_by_index(0)?;
        let name: String = index.try_get_by_index(1)?;
        let column: String = index.try_get_by_index(2)?;
        if !name.ends_with(&format!("_{column}{LENT}"))
            || columns_of(manager, &table, &name).await?.len() != 1
        {
            continue;
        }
        let names = [name];
        if holds_key(manager, &table, &column).await?
            && !indexed_otherwise(manager, &table, &column, &names).await?
        {
            continue;
        }
        manager
            .drop_index(
                Index::drop()
                    .name(&names[0])
                    .table(Alias::new(&table))
                    .to_owned(),
            )
            .await?;
    }
    Ok(())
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
