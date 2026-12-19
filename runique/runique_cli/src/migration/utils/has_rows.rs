use sea_orm::{ConnectionTrait, DbErr};
use sea_query::{Alias, Expr, Query};

/// Whether `table` has a row that meets `condition`.
pub(crate) async fn has_rows(
    db: &impl ConnectionTrait,
    table: &str,
    condition: Expr,
) -> Result<bool, DbErr> {
    let one = Query::select()
        .expr(Expr::val(1))
        .from(Alias::new(table))
        .and_where(condition)
        .limit(1)
        .to_owned();
    Ok(db.query_one(&one).await?.is_some())
}
