use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Func, Query, extension::postgres::Type};

use crate::migration::{data::enum_type::type_name, runtime::engine::postgres::finds};

/// Drops the enum type `name` unless a column still uses it. Never a cascade:
/// a type shared by several tables stays until its last column is gone. The
/// current schema only, and the array form too (`_name`).
pub(super) async fn drop_if_unused(manager: &SchemaManager<'_>, name: &str) -> Result<(), DbErr> {
    let name = type_name(name);
    let used = finds(
        manager,
        Query::select()
            .expr(Expr::val(1))
            .from((Alias::new("information_schema"), Alias::new("columns")))
            .and_where(
                Expr::col(Alias::new("udt_schema")).eq(Func::cust(Alias::new("current_schema"))),
            )
            .and_where(Expr::col(Alias::new("udt_name")).is_in([name.clone(), format!("_{name}")]))
            .limit(1),
    )
    .await?;
    if used {
        return Ok(());
    }
    manager
        .drop_type(Type::drop().if_exists().name(Alias::new(name)).to_owned())
        .await
}
