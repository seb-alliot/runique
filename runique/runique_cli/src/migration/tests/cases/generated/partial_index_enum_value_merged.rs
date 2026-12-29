pub mod database {
pub mod before {
pub mod m20260101_000000_create_genre_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::create_enum_type(manager, "genre", &["Roman", "Essai"]).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_enum_type(manager, "genre").await?;
        Ok(())
    }
}
}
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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null())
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
                    .and_where(Expr::col(Alias::new("genre")).eq("Essai"))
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
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_words_table::Migration)]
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
                    .and_where(Expr::col(Alias::new("genre")).eq("Roman"))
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
                    .and_where(Expr::col(Alias::new("genre")).eq("Essai"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}
}
pub mod m20260101_000000_alter_genre_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // WARNING: the rows on "Essai" take "Roman". `down` gives "Essai" back to the enum,
        // but can't tell these rows from the others: they stay on "Roman".
        runique_cli::migration::runtime::merge_enum_value(manager, "genre", "Essai", "Roman", &[("words", "genre")]).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::add_enum_value(manager, "genre", "Essai").await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_alter_words_table::Migration), Box::new(m20260101_000000_alter_genre_enum::Migration)]
}
}
pub mod expected {
pub mod m20260101_000000_create_genre_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::create_enum_type(manager, "genre", &["Roman"]).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_enum_type(manager, "genre").await?;
        Ok(())
    }
}
}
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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null())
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
                    .and_where(Expr::col(Alias::new("genre")).eq("Roman"))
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
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_words_table::Migration)]
}
}
}
pub mod text {
pub mod before {
pub mod m20260101_000000_create_genre_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // Nothing to run on this engine for the enum "genre":
        // applied, this migration records it.
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {

        Ok(())
    }
}
}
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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null())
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
                    .and_where(Expr::col(Alias::new("genre")).eq("Essai"))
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
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_words_table::Migration)]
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
                    .and_where(Expr::col(Alias::new("genre")).eq("Roman"))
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
                    .and_where(Expr::col(Alias::new("genre")).eq("Essai"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}
}
pub mod m20260101_000000_alter_genre_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // WARNING: the rows on "Essai" take "Roman". `down` gives "Essai" back to the enum,
        // but can't tell these rows from the others: they stay on "Roman".
        runique_cli::migration::runtime::merge_enum_value(manager, "genre", "Essai", "Roman", &[("words", "genre")]).await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {

        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_alter_words_table::Migration), Box::new(m20260101_000000_alter_genre_enum::Migration)]
}
}
pub mod expected {
pub mod m20260101_000000_create_genre_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // Nothing to run on this engine for the enum "genre":
        // applied, this migration records it.
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {

        Ok(())
    }
}
}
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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null())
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
                    .and_where(Expr::col(Alias::new("genre")).eq("Roman"))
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
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_words_table::Migration)]
}
}
}
