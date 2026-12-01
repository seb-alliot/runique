use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, ForeignKey};

/// PostgreSQL and MySQL: a foreign key is removed from its table as it is.
pub(super) async fn drop_in_place(
    manager: &SchemaManager<'_>,
    table: &str,
    name: &str,
) -> Result<(), DbErr> {
    manager
        .drop_foreign_key(
            ForeignKey::drop()
                .table(Alias::new(table))
                .name(name)
                .to_owned(),
        )
        .await
}
