use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Func, Query, Table, all};

const CONSTRAINTS: &str = "table_constraints";
const COLUMNS: &str = "key_column_usage";

/// Drops the unique constraints on `column` alone. A `unique_together` is an
/// index and no constraint: it is never among them.
pub(super) async fn drop_constraints(
    manager: &SchemaManager<'_>,
    table: &str,
    column: &str,
) -> Result<(), DbErr> {
    for name in constraints(manager, table, column).await? {
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new(table))
                    .drop_constraint(Alias::new(name))
                    .to_owned(),
            )
            .await?;
    }
    Ok(())
}

/// The names of the unique constraints on `column` alone, in the current
/// schema.
async fn constraints(
    manager: &SchemaManager<'_>,
    table: &str,
    column: &str,
) -> Result<Vec<String>, DbErr> {
    let of = |from: &str, name: &str| Expr::col((Alias::new(from), Alias::new(name)));
    let same = |name: &str| of(CONSTRAINTS, name).equals((Alias::new(COLUMNS), Alias::new(name)));
    let schema = Alias::new("information_schema");
    manager
        .get_connection()
        .query_all(
            &Query::select()
                .column((Alias::new(CONSTRAINTS), Alias::new("constraint_name")))
                .from((schema.clone(), Alias::new(CONSTRAINTS)))
                .inner_join(
                    (schema, Alias::new(COLUMNS)),
                    all![
                        same("constraint_schema"),
                        same("constraint_name"),
                        same("table_name"),
                    ],
                )
                .and_where(
                    of(CONSTRAINTS, "table_schema").eq(Func::cust(Alias::new("current_schema"))),
                )
                .and_where(of(CONSTRAINTS, "table_name").eq(table))
                .and_where(of(CONSTRAINTS, "constraint_type").eq("UNIQUE"))
                .group_by_col((Alias::new(CONSTRAINTS), Alias::new("constraint_name")))
                .and_having(of(COLUMNS, "column_name").count().eq(1i64))
                .and_having(of(COLUMNS, "column_name").max().eq(column))
                .to_owned(),
        )
        .await?
        .iter()
        .map(|row| row.try_get_by_index(0))
        .collect()
}
