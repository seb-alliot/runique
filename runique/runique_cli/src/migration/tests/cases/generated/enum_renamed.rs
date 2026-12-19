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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().default("Roman"))
                    .col(ColumnDef::new_with_type(Alias::new("second"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).null())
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
pub mod m20260101_000000_rename_kind_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_enum_type(manager, "genre", "kind").await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_enum_type(manager, "kind", "genre").await?;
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
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new_with_type(Alias::new("second"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("kind").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("second")).string().using(Expr::col(Alias::new("second")).cast_as(Alias::new("text"))))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("second")).null())
                            .to_owned(),
                    )
                    .await?;
            } else {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("second")).string().null())
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("second")).string().null().to_owned()],
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("second")).string().default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new_with_type(Alias::new("second"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("kind").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).using(Expr::col(Alias::new("second")).cast_as(Alias::new("kind"))))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("second")).null())
                            .to_owned(),
                    )
                    .await?;
            } else {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new_with_type(Alias::new("second"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("kind").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).null())
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new_with_type(Alias::new("second"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("kind").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).null().to_owned()],
        )
        .await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_rename_kind_enum::Migration), Box::new(m20260101_000000_alter_books_table::Migration)]
}
}
pub mod expected {
pub mod m20260101_000000_create_kind_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::create_enum_type(manager, "kind", &["Roman", "Essai"]).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::drop_enum_type(manager, "kind").await?;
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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Kind").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().default("Roman"))
                    .col(ColumnDef::new(Alias::new("second")).string().null())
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
vec![Box::new(m20260101_000000_create_kind_enum::Migration), Box::new(m20260101_000000_create_books_table::Migration)]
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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().default("Roman"))
                    .col(ColumnDef::new_with_type(Alias::new("second"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Genre").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).null())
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
pub mod m20260101_000000_rename_kind_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // Nothing to run on this engine for the enum "kind":
        // applied, this migration records it.
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {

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
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new_with_type(Alias::new("second"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("kind").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("second")).string().using(Expr::col(Alias::new("second")).cast_as(Alias::new("text"))))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("second")).null())
                            .to_owned(),
                    )
                    .await?;
            } else {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("second")).string().null())
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("second")).string().null().to_owned()],
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("second")).string().default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new_with_type(Alias::new("second"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("kind").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).using(Expr::col(Alias::new("second")).cast_as(Alias::new("kind"))))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("second")).null())
                            .to_owned(),
                    )
                    .await?;
            } else {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new_with_type(Alias::new("second"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("kind").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).null())
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new_with_type(Alias::new("second"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("kind").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).null().to_owned()],
        )
        .await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_rename_kind_enum::Migration), Box::new(m20260101_000000_alter_books_table::Migration)]
}
}
pub mod expected {
pub mod m20260101_000000_create_kind_enum {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // Nothing to run on this engine for the enum "kind":
        // applied, this migration records it.
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {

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
                    .col(ColumnDef::new_with_type(Alias::new("genre"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("Kind").into_iden(), variants: vec![Alias::new("Roman").into_iden(), Alias::new("Essai").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().default("Roman"))
                    .col(ColumnDef::new(Alias::new("second")).string().null())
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
vec![Box::new(m20260101_000000_create_kind_enum::Migration), Box::new(m20260101_000000_create_books_table::Migration)]
}
}
}
