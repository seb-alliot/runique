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
pub mod m20260101_000000_create_loans_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("loans"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("book_id")).integer().null())
                    .col(ColumnDef::new(Alias::new("shelf_id")).integer().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("loans_book_id_books_fkey")
                            .from(Alias::new("loans"), Alias::new("book_id"))
                            .to(Alias::new("books"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("loans_shelf_id_shelves_fkey")
                            .from(Alias::new("loans"), Alias::new("shelf_id"))
                            .to(Alias::new("shelves"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::SetNull)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_loans_book_id")
                    .table(Alias::new("loans"))
                    .col(Alias::new("book_id"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_loans_shelf_id")
                    .table(Alias::new("loans"))
                    .col(Alias::new("shelf_id"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("loans"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_books_table::Migration), Box::new(m20260101_000000_create_shelves_table::Migration), Box::new(m20260101_000000_create_loans_table::Migration)]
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

        manager
            .create_index(
                Index::create()
                    .name("provisional_idx_0")
                    .table(Alias::new("provisional"))
                    .col(Alias::new("label"))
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

        runique_cli::migration::runtime::drop_index(manager, "provisional", "provisional_idx_0").await?;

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
                    .name("idx_shelves_label")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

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

        runique_cli::migration::runtime::drop_index(manager, "shelves", "idx_shelves_label").await?;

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

        manager
            .create_index(
                Index::create()
                    .name("idx_books_label")
                    .table(Alias::new("books"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "provisional_idx_0").await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_index(
                Index::create()
                    .name("provisional_idx_0")
                    .table(Alias::new("books"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_label").await?;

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
pub mod m20260101_000000_alter_loans_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "loans",
            "loans_book_id_books_fkey",
            ForeignKey::create()
                .name("loans_book_id_shelves_fkey")
                .from(Alias::new("loans"), Alias::new("book_id"))
                .to(Alias::new("shelves"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::remove_foreign_key(
            manager,
            "loans",
            ForeignKey::create()
                .name("loans_shelf_id_shelves_fkey")
                .from(Alias::new("loans"), Alias::new("shelf_id"))
                .to(Alias::new("books"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::add_foreign_key(
            manager,
            "loans",
            ForeignKey::create()
                .name("loans_shelf_id_shelves_fkey")
                .from(Alias::new("loans"), Alias::new("shelf_id"))
                .to(Alias::new("shelves"), Alias::new("id"))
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
            "loans",
            ForeignKey::create()
                .name("loans_shelf_id_shelves_fkey")
                .from(Alias::new("loans"), Alias::new("shelf_id"))
                .to(Alias::new("shelves"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::add_foreign_key(
            manager,
            "loans",
            ForeignKey::create()
                .name("loans_shelf_id_shelves_fkey")
                .from(Alias::new("loans"), Alias::new("shelf_id"))
                .to(Alias::new("books"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "loans",
            "loans_book_id_shelves_fkey",
            ForeignKey::create()
                .name("loans_book_id_books_fkey")
                .from(Alias::new("loans"), Alias::new("book_id"))
                .to(Alias::new("shelves"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;
        Ok(())
    }
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_rename_provisional_table::Migration), Box::new(m20260101_000000_rename_shelves_table::Migration), Box::new(m20260101_000000_rename_books_table::Migration), Box::new(m20260101_000000_alter_loans_table::Migration)]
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
                    .col(ColumnDef::new(Alias::new("label")).string().null())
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
pub mod m20260101_000000_create_loans_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("loans"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("book_id")).integer().null())
                    .col(ColumnDef::new(Alias::new("shelf_id")).integer().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("loans_book_id_shelves_fkey")
                            .from(Alias::new("loans"), Alias::new("book_id"))
                            .to(Alias::new("shelves"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("loans_shelf_id_shelves_fkey")
                            .from(Alias::new("loans"), Alias::new("shelf_id"))
                            .to(Alias::new("shelves"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::SetNull)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_loans_book_id")
                    .table(Alias::new("loans"))
                    .col(Alias::new("book_id"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_loans_shelf_id")
                    .table(Alias::new("loans"))
                    .col(Alias::new("shelf_id"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("loans"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_books_table::Migration), Box::new(m20260101_000000_create_shelves_table::Migration), Box::new(m20260101_000000_create_loans_table::Migration)]
}
}
}
pub use database as text;
