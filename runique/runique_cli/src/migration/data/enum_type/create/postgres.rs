use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Func, Query, extension::postgres::Type};

use crate::migration::{data::enum_type::type_name, runtime::engine::postgres::finds};

/// Creates the enum type `name` with `values`, unless a type of that name is
/// already there: PostgreSQL has no `CREATE TYPE IF NOT EXISTS`, so its
/// catalogue is asked first. Only a type the current schema path reaches
/// counts, as for a table.
pub(super) async fn create_if_missing(
    manager: &SchemaManager<'_>,
    name: &str,
    values: &[&str],
) -> Result<(), DbErr> {
    let name = type_name(name);
    let exists = finds(
        manager,
        Query::select()
            .expr(Expr::val(1))
            .from((Alias::new("pg_catalog"), Alias::new("pg_type")))
            .and_where(Expr::col(Alias::new("typname")).eq(name.clone()))
            .and_where(
                Func::cust(Alias::new("pg_type_is_visible"))
                    .arg(Expr::col(Alias::new("oid")))
                    .into(),
            )
            .limit(1),
    )
    .await?;
    if exists {
        return Ok(());
    }
    manager
        .create_type(
            Type::create()
                .as_enum(Alias::new(name))
                .values(values.iter().map(|value| Alias::new(*value)))
                .to_owned(),
        )
        .await
}
