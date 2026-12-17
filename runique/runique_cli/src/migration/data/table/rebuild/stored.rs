//! What SQLite holds of a table, read through sea: the names are values
//! bound to the request, or identifiers sea quotes.
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManagerConnection;
use sea_query::{Alias, Expr, ExprTrait, Query};

const SCHEMA: &str = "sqlite_master";
const SEQUENCES: &str = "sqlite_sequence";

/// An index or a trigger of a table, with the text that creates it.
pub(super) struct Beside {
    pub(super) name: String,
    pub(super) sql: String,
}

/// The `CREATE TABLE` of `table`; `None` when there is no such table.
pub(super) async fn create_table_of(
    db: &SchemaManagerConnection<'_>,
    table: &str,
) -> Result<Option<String>, DbErr> {
    db.query_one(
        &Query::select()
            .column(Alias::new("sql"))
            .from(Alias::new(SCHEMA))
            .and_where(Expr::col(Alias::new("type")).eq("table"))
            .and_where(Expr::col(Alias::new("name")).eq(table))
            .to_owned(),
    )
    .await?
    .map(|row| row.try_get_by_index(0))
    .transpose()
}

/// The indexes and the triggers of `table`, which go with it. The index of a
/// `UNIQUE` or of a primary key has no text: the table creates it.
pub(super) async fn beside(
    db: &SchemaManagerConnection<'_>,
    table: &str,
) -> Result<Vec<Beside>, DbErr> {
    db.query_all(
        &Query::select()
            .columns([Alias::new("name"), Alias::new("sql")])
            .from(Alias::new(SCHEMA))
            .and_where(Expr::col(Alias::new("type")).ne("table"))
            .and_where(Expr::col(Alias::new("tbl_name")).eq(table))
            .and_where(Expr::col(Alias::new("sql")).is_not_null())
            .to_owned(),
    )
    .await?
    .iter()
    .map(|row| {
        Ok(Beside {
            name: row.try_get_by_index(0)?,
            sql: row.try_get_by_index(1)?,
        })
    })
    .collect()
}

/// Whether the connection enforces the foreign keys.
pub(super) async fn enforces_keys(db: &SchemaManagerConnection<'_>) -> Result<bool, DbErr> {
    let on: Option<i32> = db
        .query_one(
            &Query::select()
                .column(Alias::new("foreign_keys"))
                .from(Alias::new("pragma_foreign_keys"))
                .to_owned(),
        )
        .await?
        .map(|row| row.try_get_by_index(0))
        .transpose()?;
    Ok(on != Some(0))
}

pub(super) async fn has_rows(db: &SchemaManagerConnection<'_>, table: &str) -> Result<bool, DbErr> {
    db.query_one(
        &Query::select()
            .expr(Expr::val(1))
            .from(Alias::new(table))
            .limit(1)
            .to_owned(),
    )
    .await
    .map(|row| row.is_some())
}

/// The last key an `AUTOINCREMENT` table gave; `None` before its first row.
pub(super) async fn last_key(
    db: &SchemaManagerConnection<'_>,
    table: &str,
) -> Result<Option<i64>, DbErr> {
    db.query_one(
        &Query::select()
            .column(Alias::new("seq"))
            .from(Alias::new(SEQUENCES))
            .and_where(Expr::col(Alias::new("name")).eq(table))
            .to_owned(),
    )
    .await?
    .map(|row| row.try_get_by_index(0))
    .transpose()
}

/// Gives `table` back the last key it gave: copying its rows only counts the
/// ones still there, and the key of a deleted row would be given again.
pub(super) async fn put_last_key(
    db: &SchemaManagerConnection<'_>,
    table: &str,
    key: i64,
) -> Result<(), DbErr> {
    let updated = db
        .execute(
            &Query::update()
                .table(Alias::new(SEQUENCES))
                .value(Alias::new("seq"), key)
                .and_where(Expr::col(Alias::new("name")).eq(table))
                .to_owned(),
        )
        .await?;
    if updated.rows_affected() == 0 {
        db.execute(
            &Query::insert()
                .into_table(Alias::new(SEQUENCES))
                .columns([Alias::new("name"), Alias::new("seq")])
                .values_panic([table.into(), key.into()])
                .to_owned(),
        )
        .await?;
    }
    Ok(())
}
