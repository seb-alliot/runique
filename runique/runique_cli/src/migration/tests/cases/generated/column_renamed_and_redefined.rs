pub mod database {
pub mod before {
pub mod m20260101_000000_create_books_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("books"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("title")).string().null().unique_key())
                    .col(ColumnDef::new(Alias::new("pages")).integer().not_null().default(1))
                    .to_owned()
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("books"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_books_table::Migration)]
}
}
pub mod after {
pub mod m20260101_000000_alter_books_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("title"), Alias::new("name"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("pages"), Alias::new("sheets"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_unique(manager, "books", "name").await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("books"))
                        .modify_column(ColumnDef::new(Alias::new("name")).string().not_null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("name")).string().not_null().to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("books"))
                        .modify_column(ColumnDef::new(Alias::new("sheets")).integer().not_null().unique_key().default(2))
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("sheets")).integer().not_null().unique_key().default(2).to_owned()],
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_unique(manager, "books", "sheets").await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("books"))
                        .modify_column(ColumnDef::new(Alias::new("sheets")).integer().not_null().default(1))
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("sheets")).integer().not_null().default(1).to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("books"))
                        .modify_column(ColumnDef::new(Alias::new("name")).string().null().unique_key())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("name")).string().null().unique_key().to_owned()],
        )
        .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("sheets"), Alias::new("pages"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("name"), Alias::new("title"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_alter_books_table::Migration)]
}
}
pub mod expected {
pub mod m20260101_000000_create_books_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("books"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("name")).string().not_null())
                    .col(ColumnDef::new(Alias::new("sheets")).integer().not_null().unique_key().default(2))
                    .to_owned()
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("books"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_books_table::Migration)]
}
}
}
pub use database as text;
