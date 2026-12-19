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
                    .col(ColumnDef::new(Alias::new("title")).string().null())
                    .col(ColumnDef::new(Alias::new("tome")).integer().null())
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_title_tome_uniq")
                    .table(Alias::new("books"))
                    .col(Alias::new("title"))
                    .col(Alias::new("tome"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_title")
                    .table(Alias::new("books"))
                    .col(Alias::new("title"))
                    .to_owned(),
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
        runique_cli::migration::runtime::drop_index(manager, "books", "books_title_tome_uniq").await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_title").await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("title"), Alias::new("name"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_name_tome_uniq")
                    .table(Alias::new("books"))
                    .col(Alias::new("name"))
                    .col(Alias::new("tome"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_name")
                    .table(Alias::new("books"))
                    .col(Alias::new("name"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_name").await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "books_name_tome_uniq").await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("name"), Alias::new("title"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_title")
                    .table(Alias::new("books"))
                    .col(Alias::new("title"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_title_tome_uniq")
                    .table(Alias::new("books"))
                    .col(Alias::new("title"))
                    .col(Alias::new("tome"))
                    .unique()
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
                    .col(ColumnDef::new(Alias::new("name")).string().null())
                    .col(ColumnDef::new(Alias::new("tome")).integer().null())
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_name_tome_uniq")
                    .table(Alias::new("books"))
                    .col(Alias::new("name"))
                    .col(Alias::new("tome"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_name")
                    .table(Alias::new("books"))
                    .col(Alias::new("name"))
                    .to_owned(),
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
