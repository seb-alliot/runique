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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).null())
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
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_books_table::Migration)]
}
}
pub mod after {
pub mod m20260101_000000_extend_genre_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_enum_value(manager, "genre", "Roman", "Novel", &[("books", "genre"), ("books", "other")]).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_enum_value(manager, "genre", "Novel", "Roman", &[("books", "genre"), ("books", "other")]).await?;
        Ok(())
    }
}
}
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
                    .add_column(ColumnDef::new_with_type(Alias::new("other"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Novel").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().default("Novel"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_column(manager, "books", "other").await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_extend_genre_enum::Migration), Box::new(m20260101_000000_alter_books_table::Migration)]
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
        runique_cli::migration::runtime::create_enum_type(manager, "genre", &["Novel", "Essai"]).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_enum_type(manager, "genre").await?;
        Ok(())
    }
}
}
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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Novel").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).null())
                    .col(ColumnDef::new_with_type(Alias::new("other"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Novel").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().default("Novel"))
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
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_books_table::Migration)]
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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).null())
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
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_books_table::Migration)]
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
                    .add_column(ColumnDef::new_with_type(Alias::new("other"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Novel").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().default("Novel"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_column(manager, "books", "other").await?;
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
        runique_cli::migration::runtime::rename_enum_value(manager, "genre", "Roman", "Novel", &[("books", "genre"), ("books", "other")]).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_enum_value(manager, "genre", "Novel", "Roman", &[("books", "genre"), ("books", "other")]).await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_alter_books_table::Migration), Box::new(m20260101_000000_alter_genre_enum::Migration)]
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
        runique_cli::migration::runtime::create_enum_type(manager, "genre", &["Novel", "Essai"]).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_enum_type(manager, "genre").await?;
        Ok(())
    }
}
}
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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Novel").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).null())
                    .col(ColumnDef::new_with_type(Alias::new("other"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Novel").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().default("Novel"))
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
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_books_table::Migration)]
}
}
}
