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
                    .col(ColumnDef::new(Alias::new("a")).string().null())
                    .col(ColumnDef::new(Alias::new("b")).integer().null())
                    .col(ColumnDef::new(Alias::new("c")).string().null())
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_a_b_uniq")
                    .table(Alias::new("books"))
                    .col(Alias::new("a"))
                    .col(Alias::new("b"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_c")
                    .table(Alias::new("books"))
                    .col(Alias::new("c"))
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
        runique_cli::migration::runtime::drop_index(manager, "books", "books_a_b_uniq").await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_c").await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("c"), Alias::new("provisional column"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("b"), Alias::new("c"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("a"), Alias::new("b"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("provisional column"), Alias::new("a"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_b_c_uniq")
                    .table(Alias::new("books"))
                    .col(Alias::new("b"))
                    .col(Alias::new("c"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_c")
                    .table(Alias::new("books"))
                    .col(Alias::new("c"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_c").await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "books_b_c_uniq").await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("a"), Alias::new("provisional column"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("b"), Alias::new("a"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("c"), Alias::new("b"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("provisional column"), Alias::new("c"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_c")
                    .table(Alias::new("books"))
                    .col(Alias::new("c"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_a_b_uniq")
                    .table(Alias::new("books"))
                    .col(Alias::new("a"))
                    .col(Alias::new("b"))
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
                    .col(ColumnDef::new(Alias::new("a")).string().null())
                    .col(ColumnDef::new(Alias::new("b")).string().null())
                    .col(ColumnDef::new(Alias::new("c")).integer().null())
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_b_c_uniq")
                    .table(Alias::new("books"))
                    .col(Alias::new("b"))
                    .col(Alias::new("c"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_c")
                    .table(Alias::new("books"))
                    .col(Alias::new("c"))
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
