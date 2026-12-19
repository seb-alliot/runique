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
                    .col(ColumnDef::new(Alias::new("label")).string().null())
                    .col(ColumnDef::new(Alias::new("note")).string().null())
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_label")
                    .table(Alias::new("books"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_note")
                    .table(Alias::new("books"))
                    .col(Alias::new("note"))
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
pub mod m20260101_000000_create_shelves_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("shelves"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("label")).string().null())
                    .col(ColumnDef::new(Alias::new("size")).integer().null())
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_label")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("shelves"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_books_table::Migration), Box::new(m20260101_000000_create_shelves_table::Migration)]
}
}
pub mod after {
pub mod m20260101_000000_rename_provisional_table {
// runique: renamed table shelves
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("shelves"), Alias::new("provisional"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "provisional", "idx_shelves_label").await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_label")
                    .table(Alias::new("provisional"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("provisional"), Alias::new("shelves"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}
}
pub mod m20260101_000000_rename_shelves_table {
// runique: renamed table books
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("books"), Alias::new("shelves"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_note")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("note"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "shelves", "idx_books_note").await?;

        runique_cli::migration::runtime::drop_index(manager, "shelves", "idx_books_label").await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_index(
                Index::create()
                    .name("idx_books_label")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_note")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("note"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "shelves", "idx_shelves_note").await?;

        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("shelves"), Alias::new("books"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}
}
pub mod m20260101_000000_rename_books_table {
// runique: renamed table provisional
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("provisional"), Alias::new("books"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("books"), Alias::new("provisional"))
                    .to_owned(),
            )
            .await?;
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
                    .rename_column(Alias::new("label"), Alias::new("name"))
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

        runique_cli::migration::runtime::drop_column(manager, "books", "size").await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .add_column(ColumnDef::new(Alias::new("size")).integer().null())
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_name").await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("name"), Alias::new("label"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}
}
pub mod m20260101_000000_alter_shelves_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("shelves"))
                    .add_column(ColumnDef::new(Alias::new("shelf_id")).integer().null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_shelf_id")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("shelf_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::add_foreign_key(
            manager,
            "shelves",
            ForeignKey::create()
                .name("shelves_shelf_id_books_fkey")
                .from(Alias::new("shelves"), Alias::new("shelf_id"))
                .to(Alias::new("books"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::remove_foreign_key(
            manager,
            "shelves",
            ForeignKey::create()
                .name("shelves_shelf_id_books_fkey")
                .from(Alias::new("shelves"), Alias::new("shelf_id"))
                .to(Alias::new("books"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::drop_index(manager, "shelves", "idx_shelves_shelf_id").await?;

        runique_cli::migration::runtime::drop_column(manager, "shelves", "shelf_id").await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_rename_provisional_table::Migration), Box::new(m20260101_000000_rename_shelves_table::Migration), Box::new(m20260101_000000_rename_books_table::Migration), Box::new(m20260101_000000_alter_books_table::Migration), Box::new(m20260101_000000_alter_shelves_table::Migration)]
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
                    .to_owned()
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
pub mod m20260101_000000_create_shelves_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("shelves"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("label")).string().null())
                    .col(ColumnDef::new(Alias::new("note")).string().null())
                    .col(ColumnDef::new(Alias::new("shelf_id")).integer().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("shelves_shelf_id_books_fkey")
                            .from(Alias::new("shelves"), Alias::new("shelf_id"))
                            .to(Alias::new("books"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::SetNull)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_note")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("note"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_shelf_id")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("shelf_id"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("shelves"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_books_table::Migration), Box::new(m20260101_000000_create_shelves_table::Migration)]
}
}
}
pub use database as text;
