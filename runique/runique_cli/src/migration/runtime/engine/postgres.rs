//! PostgreSQL: what several of its cases ask the database.
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::SelectStatement;

/// Whether `query` finds a row.
pub(crate) async fn finds(
    manager: &SchemaManager<'_>,
    query: &SelectStatement,
) -> Result<bool, DbErr> {
    Ok(manager.get_connection().query_one(query).await?.is_some())
}
