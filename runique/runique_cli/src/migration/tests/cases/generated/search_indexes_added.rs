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
        runique_cli::migration::runtime::create_extension(manager, "unaccent").await?;

        runique_cli::migration::runtime::create_extension(manager, "pg_trgm").await?;

        manager
            .create_index(
                Index::create()
                    .name("words_contains")
                    .table(Alias::new("words"))
                    .index_type(IndexType::Custom(Alias::new("gin").into_iden()))
                    .col(IndexColumn::from(Alias::new("word")).with_operator_class(Alias::new("gin_trgm_ops")))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("words_icontains")
                    .table(Alias::new("words"))
                    .index_type(IndexType::Custom(Alias::new("gin").into_iden()))
                    .col(IndexColumn::from(Func::lower(Expr::col(Alias::new("word")))).with_operator_class(Alias::new("gin_trgm_ops")))
                    .and_where(Expr::col(Alias::new("guild")).is_not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("words_text")
                    .table(Alias::new("words"))
                    .index_type(IndexType::Custom(Alias::new("gin").into_iden()))
                    .col(Func::cust(Alias::new("to_tsvector")).arg("simple").arg(Expr::col(Alias::new("guild"))))
                    .col(Func::cust(Alias::new("to_tsvector")).arg("simple").arg(Expr::col(Alias::new("word"))))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_index(manager, "words", "words_text").await?;

        runique_cli::migration::runtime::drop_index(manager, "words", "words_icontains").await?;

        runique_cli::migration::runtime::drop_index(manager, "words", "words_contains").await?;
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
        runique_cli::migration::runtime::create_extension(manager, "unaccent").await?;

        runique_cli::migration::runtime::create_extension(manager, "pg_trgm").await?;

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
                    .name("words_contains")
                    .table(Alias::new("words"))
                    .index_type(IndexType::Custom(Alias::new("gin").into_iden()))
                    .col(IndexColumn::from(Alias::new("word")).with_operator_class(Alias::new("gin_trgm_ops")))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("words_icontains")
                    .table(Alias::new("words"))
                    .index_type(IndexType::Custom(Alias::new("gin").into_iden()))
                    .col(IndexColumn::from(Func::lower(Expr::col(Alias::new("word")))).with_operator_class(Alias::new("gin_trgm_ops")))
                    .and_where(Expr::col(Alias::new("guild")).is_not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("words_text")
                    .table(Alias::new("words"))
                    .index_type(IndexType::Custom(Alias::new("gin").into_iden()))
                    .col(Func::cust(Alias::new("to_tsvector")).arg("simple").arg(Expr::col(Alias::new("guild"))))
                    .col(Func::cust(Alias::new("to_tsvector")).arg("simple").arg(Expr::col(Alias::new("word"))))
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
