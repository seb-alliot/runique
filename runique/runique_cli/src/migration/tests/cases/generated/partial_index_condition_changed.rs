pub mod database {
pub mod before {
pub mod m20260101_000000_create_words_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("words"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("guild")).string().null())
                    .col(ColumnDef::new(Alias::new("word")).string().not_null())
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("words_kept")
                    .table(Alias::new("words"))
                    .col(Alias::new("word"))
                    .and_where(Expr::col(Alias::new("guild")).ne("g"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("words"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_words_table::Migration)]
}
}
pub mod after {
pub mod m20260101_000000_alter_words_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_index(manager, "words", "words_kept").await?;

        manager
            .create_index(
                Index::create()
                    .name("words_kept")
                    .table(Alias::new("words"))
                    .col(Alias::new("word"))
                    .and_where(Expr::col(Alias::new("guild")).ne("h"))
                    .and_where(Expr::col(Alias::new("guild")).is_not_null())
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_index(manager, "words", "words_kept").await?;

        manager
            .create_index(
                Index::create()
                    .name("words_kept")
                    .table(Alias::new("words"))
                    .col(Alias::new("word"))
                    .and_where(Expr::col(Alias::new("guild")).ne("g"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_alter_words_table::Migration)]
}
}
pub mod expected {
pub mod m20260101_000000_create_words_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("words"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("guild")).string().null())
                    .col(ColumnDef::new(Alias::new("word")).string().not_null())
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("words_kept")
                    .table(Alias::new("words"))
                    .col(Alias::new("word"))
                    .and_where(Expr::col(Alias::new("guild")).ne("h"))
                    .and_where(Expr::col(Alias::new("guild")).is_not_null())
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("words"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_words_table::Migration)]
}
}
}
pub use database as text;
