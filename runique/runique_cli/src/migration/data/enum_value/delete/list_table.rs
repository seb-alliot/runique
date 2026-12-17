use sea_orm::{ConnectionTrait, DbBackend, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Func, Query};

use crate::migration::runtime::engine::backend;

/// The column of a list table that names the owner of the value.
pub(super) const OWNER: &str = "owner_id";
const VALUE: &str = "value";

/// Whether `table`, whose enum is in `column`, is the table of a list field
/// (`checkbox` / `multichoice`): an id, an owner, a value, and nothing else,
/// each value once per owner. A row holds nothing more than that, so one
/// that says the same as another can go. A table with any other column is
/// not one, whatever its names.
pub(super) async fn is_list_table(
    manager: &SchemaManager<'_>,
    table: &str,
    column: &str,
) -> Result<bool, DbErr> {
    if column != VALUE {
        return Ok(false);
    }
    let mut columns = columns_of(manager, table).await?;
    columns.sort();
    Ok(columns == ["id", OWNER, VALUE]
        && manager
            .has_index(table, format!("{table}_{OWNER}_{VALUE}_uniq"))
            .await?)
}

/// The names of the columns of `table`.
async fn columns_of(manager: &SchemaManager<'_>, table: &str) -> Result<Vec<String>, DbErr> {
    let mut query = Query::select();
    match backend(manager) {
        DbBackend::Sqlite => query.column(Alias::new("name")).from_function(
            Func::cust(Alias::new("pragma_table_info")).arg(table),
            Alias::new("table_columns"),
        ),
        engine => query
            .column(Alias::new("column_name"))
            .from((Alias::new("information_schema"), Alias::new("columns")))
            .and_where(
                Expr::col(Alias::new("table_schema")).eq(if engine == DbBackend::MySql {
                    Expr::cust("DATABASE()")
                } else {
                    Func::cust(Alias::new("current_schema")).into()
                }),
            )
            .and_where(Expr::col(Alias::new("table_name")).eq(table)),
    };
    manager
        .get_connection()
        .query_all(&query)
        .await?
        .iter()
        .map(|row| row.try_get_by_index(0))
        .collect()
}
