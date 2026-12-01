use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;
use sea_query::ForeignKeyCreateStatement;

/// PostgreSQL and MySQL: a foreign key is added to its table as it is.
pub(super) async fn add_in_place(
    manager: &SchemaManager<'_>,
    key: ForeignKeyCreateStatement,
) -> Result<(), DbErr> {
    manager.create_foreign_key(key).await
}
