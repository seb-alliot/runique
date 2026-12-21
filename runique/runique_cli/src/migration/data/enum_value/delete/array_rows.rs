//! The rows of a column that holds an array of an enum: PostgreSQL only.
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Func, Query, extension::postgres::PgFunc};

use super::rows::of_enum;

/// The rows whose `column`, an array of the enum `name`, has `value` in it.
pub(in crate::migration::data::enum_value) fn array_holds(
    name: &str,
    column: &str,
    value: &str,
) -> Expr {
    of_enum(name, value).eq(PgFunc::any(Expr::col(Alias::new(column))))
}

/// Puts `to` wherever `from` is in the arrays of `place` (table, column).
pub(super) async fn merge_in_arrays(
    manager: &SchemaManager<'_>,
    name: &str,
    place: (&str, &str),
    from: &str,
    to: &str,
) -> Result<(), DbErr> {
    let (table, column) = place;
    let replaced = Func::cust(Alias::new("array_replace")).args([
        Expr::col(Alias::new(column)),
        of_enum(name, from),
        of_enum(name, to),
    ]);
    manager
        .get_connection()
        .execute(
            &Query::update()
                .table(Alias::new(table))
                .value(Alias::new(column), replaced)
                .and_where(array_holds(name, column, from))
                .to_owned(),
        )
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use sea_query::PostgresQueryBuilder;

    use super::*;

    #[test]
    fn a_value_is_looked_for_in_the_array() {
        let rows = Query::select()
            .expr(Expr::val(1))
            .from(Alias::new("rules"))
            .and_where(array_holds("\"Sanction\"", "actions", "BAN"))
            .to_string(PostgresQueryBuilder);
        assert_eq!(
            rows,
            r#"SELECT 1 FROM "rules" WHERE (CAST('BAN' AS "Sanction")) = ANY("actions")"#
        );
    }
}
