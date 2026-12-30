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
                    .col(ColumnDef::new(Alias::new("title")).string().null())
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
pub mod m20260101_000000_create_books_genres_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("books_genres"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).big_integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("owner_id")).integer().not_null())
                    .col(ColumnDef::new_with_type(Alias::new("value"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("books_genres_owner_id_books_fkey")
                            .from(Alias::new("books_genres"), Alias::new("owner_id"))
                            .to(Alias::new("books"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_genres_owner_id_value_uniq")
                    .table(Alias::new("books_genres"))
                    .col(Alias::new("owner_id"))
                    .col(Alias::new("value"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_genres_value_owner_id")
                    .table(Alias::new("books_genres"))
                    .col(Alias::new("value"))
                    .col(Alias::new("owner_id"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("books_genres"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_books_table::Migration), Box::new(m20260101_000000_create_books_genres_table::Migration)]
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
        runique_cli::migration::runtime::rename_enum_value(manager, "genre", "Roman", "Novel", &[("books_styles", "value")]).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_enum_value(manager, "genre", "Novel", "Roman", &[("books_styles", "value")]).await?;
        Ok(())
    }
}
}
pub mod m20260101_000000_rename_books_styles_table {
// runique: renamed table books_genres
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("books_genres"), Alias::new("books_styles"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_styles_owner_id_value_uniq")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("owner_id"))
                    .col(Alias::new("value"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books_styles", "books_genres_owner_id_value_uniq").await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_styles_value_owner_id")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("value"))
                    .col(Alias::new("owner_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books_styles", "idx_books_genres_value_owner_id").await?;

        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "books_styles",
            "books_genres_owner_id_books_fkey",
            ForeignKey::create()
                .name("books_styles_owner_id_books_fkey")
                .from(Alias::new("books_styles"), Alias::new("owner_id"))
                .to(Alias::new("books"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "books_styles",
            "books_styles_owner_id_books_fkey",
            ForeignKey::create()
                .name("books_genres_owner_id_books_fkey")
                .from(Alias::new("books_styles"), Alias::new("owner_id"))
                .to(Alias::new("books"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_genres_value_owner_id")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("value"))
                    .col(Alias::new("owner_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books_styles", "idx_books_styles_value_owner_id").await?;

        manager
            .create_index(
                Index::create()
                    .name("books_genres_owner_id_value_uniq")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("owner_id"))
                    .col(Alias::new("value"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books_styles", "books_styles_owner_id_value_uniq").await?;

        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("books_styles"), Alias::new("books_genres"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_extend_genre_enum::Migration), Box::new(m20260101_000000_rename_books_styles_table::Migration)]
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
                    .col(ColumnDef::new(Alias::new("title")).string().null())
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
pub mod m20260101_000000_create_books_styles_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("books_styles"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).big_integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("owner_id")).integer().not_null())
                    .col(ColumnDef::new_with_type(Alias::new("value"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Novel").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("books_styles_owner_id_books_fkey")
                            .from(Alias::new("books_styles"), Alias::new("owner_id"))
                            .to(Alias::new("books"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_styles_owner_id_value_uniq")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("owner_id"))
                    .col(Alias::new("value"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_styles_value_owner_id")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("value"))
                    .col(Alias::new("owner_id"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("books_styles"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_books_table::Migration), Box::new(m20260101_000000_create_books_styles_table::Migration)]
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
                    .col(ColumnDef::new(Alias::new("title")).string().null())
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
pub mod m20260101_000000_create_books_genres_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("books_genres"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).big_integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("owner_id")).integer().not_null())
                    .col(ColumnDef::new_with_type(Alias::new("value"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("books_genres_owner_id_books_fkey")
                            .from(Alias::new("books_genres"), Alias::new("owner_id"))
                            .to(Alias::new("books"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_genres_owner_id_value_uniq")
                    .table(Alias::new("books_genres"))
                    .col(Alias::new("owner_id"))
                    .col(Alias::new("value"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_genres_value_owner_id")
                    .table(Alias::new("books_genres"))
                    .col(Alias::new("value"))
                    .col(Alias::new("owner_id"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("books_genres"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_books_table::Migration), Box::new(m20260101_000000_create_books_genres_table::Migration)]
}
}
pub mod after {
pub mod m20260101_000000_rename_books_styles_table {
// runique: renamed table books_genres
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("books_genres"), Alias::new("books_styles"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_styles_owner_id_value_uniq")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("owner_id"))
                    .col(Alias::new("value"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books_styles", "books_genres_owner_id_value_uniq").await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_styles_value_owner_id")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("value"))
                    .col(Alias::new("owner_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books_styles", "idx_books_genres_value_owner_id").await?;

        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "books_styles",
            "books_genres_owner_id_books_fkey",
            ForeignKey::create()
                .name("books_styles_owner_id_books_fkey")
                .from(Alias::new("books_styles"), Alias::new("owner_id"))
                .to(Alias::new("books"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "books_styles",
            "books_styles_owner_id_books_fkey",
            ForeignKey::create()
                .name("books_genres_owner_id_books_fkey")
                .from(Alias::new("books_styles"), Alias::new("owner_id"))
                .to(Alias::new("books"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_genres_value_owner_id")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("value"))
                    .col(Alias::new("owner_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books_styles", "idx_books_styles_value_owner_id").await?;

        manager
            .create_index(
                Index::create()
                    .name("books_genres_owner_id_value_uniq")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("owner_id"))
                    .col(Alias::new("value"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books_styles", "books_styles_owner_id_value_uniq").await?;

        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("books_styles"), Alias::new("books_genres"))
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
        runique_cli::migration::runtime::rename_enum_value(manager, "genre", "Roman", "Novel", &[("books_styles", "value")]).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_enum_value(manager, "genre", "Novel", "Roman", &[("books_styles", "value")]).await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_rename_books_styles_table::Migration), Box::new(m20260101_000000_alter_genre_enum::Migration)]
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
                    .col(ColumnDef::new(Alias::new("title")).string().null())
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
pub mod m20260101_000000_create_books_styles_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("books_styles"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).big_integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("owner_id")).integer().not_null())
                    .col(ColumnDef::new_with_type(Alias::new("value"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Novel").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("books_styles_owner_id_books_fkey")
                            .from(Alias::new("books_styles"), Alias::new("owner_id"))
                            .to(Alias::new("books"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("books_styles_owner_id_value_uniq")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("owner_id"))
                    .col(Alias::new("value"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_styles_value_owner_id")
                    .table(Alias::new("books_styles"))
                    .col(Alias::new("value"))
                    .col(Alias::new("owner_id"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("books_styles"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_genre_enum::Migration), Box::new(m20260101_000000_create_books_table::Migration), Box::new(m20260101_000000_create_books_styles_table::Migration)]
}
}
}
