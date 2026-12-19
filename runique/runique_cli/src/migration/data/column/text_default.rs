use sea_orm::DbBackend;
use sea_orm_migration::SchemaManager;
use sea_query::Expr;

use crate::migration::runtime::engine::backend;

/// The default `value` of a column that holds a text, a blob or a JSON.
/// MySQL only takes an expression there, never a plain value: a value in
/// parentheses is one.
pub fn text_default(manager: &SchemaManager<'_>, value: impl Into<Expr>) -> Expr {
    match backend(manager) {
        DbBackend::MySql => Expr::tuple([value.into()]),
        _ => value.into(),
    }
}
