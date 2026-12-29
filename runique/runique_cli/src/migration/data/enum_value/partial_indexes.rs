//! The partial indexes of PostgreSQL whose condition compares with a value
//! of an enum. The condition holds the value in the type it was written
//! with, and PostgreSQL refuses to give a column another type under it.
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Func, Index, Query};

use crate::migration::data::enum_type::quoted_name;

/// An index taken away, with the text that creates it.
pub(super) struct Aside {
    name: String,
    created_by: String,
}

/// Drops the partial indexes of `tables` whose condition holds a value of
/// the enum `name`, and gives them back for `put_back`. To be called while
/// the type still has its name: the text of each one says it.
pub(super) async fn take_aside(
    manager: &SchemaManager<'_>,
    name: &str,
    tables: &[&str],
) -> Result<Vec<Aside>, DbErr> {
    let of_type = format!("::{}", quoted_name(name));
    let aside: Vec<Aside> = partial_indexes(manager, tables)
        .await?
        .into_iter()
        .filter(|index| index.created_by.contains(&of_type))
        .collect();
    for index in &aside {
        manager
            .drop_index(Index::drop().name(&index.name).to_owned())
            .await?;
    }
    Ok(aside)
}

/// Creates the indexes again, by the text PostgreSQL gave for each: sea has
/// no way to read a condition back.
pub(super) async fn put_back(manager: &SchemaManager<'_>, aside: &[Aside]) -> Result<(), DbErr> {
    for index in aside {
        manager
            .get_connection()
            .execute_unprepared(&index.created_by)
            .await?;
    }
    Ok(())
}

async fn partial_indexes(
    manager: &SchemaManager<'_>,
    tables: &[&str],
) -> Result<Vec<Aside>, DbErr> {
    const INDEXES: &str = "pg_index";
    const NAMES: &str = "index_names";
    const TABLES: &str = "table_names";
    let catalog = || Alias::new("pg_catalog");
    let of = |from: &str, name: &str| Expr::col((Alias::new(from), Alias::new(name)));
    let same = |from: &str, id: &str| of(from, "oid").equals((Alias::new(INDEXES), Alias::new(id)));
    manager
        .get_connection()
        .query_all(
            &Query::select()
                .column((Alias::new(NAMES), Alias::new("relname")))
                .expr(Func::cust(Alias::new("pg_get_indexdef")).arg(of(INDEXES, "indexrelid")))
                .from((catalog(), Alias::new(INDEXES)))
                .join_as(
                    sea_query::JoinType::InnerJoin,
                    (catalog(), Alias::new("pg_class")),
                    Alias::new(NAMES),
                    same(NAMES, "indexrelid"),
                )
                .join_as(
                    sea_query::JoinType::InnerJoin,
                    (catalog(), Alias::new("pg_class")),
                    Alias::new(TABLES),
                    same(TABLES, "indrelid"),
                )
                .and_where(of(INDEXES, "indpred").is_not_null())
                .and_where(of(TABLES, "relname").is_in(tables.iter().copied()))
                .and_where(
                    Func::cust(Alias::new("pg_table_is_visible"))
                        .arg(of(TABLES, "oid"))
                        .into(),
                )
                .to_owned(),
        )
        .await?
        .iter()
        .map(|row| {
            Ok(Aside {
                name: row.try_get_by_index(0)?,
                created_by: row.try_get_by_index(1)?,
            })
        })
        .collect()
}
