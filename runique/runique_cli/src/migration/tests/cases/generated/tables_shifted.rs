pub mod database {
pub mod before {
pub mod m20260101_000000_create_authors_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("authors"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("name")).string().null())
                    .to_owned()
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("authors"))
                .to_owned())
            .await?;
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
                    .col(ColumnDef::new(Alias::new("label")).string().null())
                    .col(ColumnDef::new(Alias::new("parent_id")).integer().null())
                    .col(ColumnDef::new(Alias::new("author_id")).integer().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("books_author_id_authors_fkey")
                            .from(Alias::new("books"), Alias::new("author_id"))
                            .to(Alias::new("authors"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("books_parent_id_books_fkey")
                            .from(Alias::new("books"), Alias::new("parent_id"))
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
                    .name("idx_books_label")
                    .table(Alias::new("books"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_author_id")
                    .table(Alias::new("books"))
                    .col(Alias::new("author_id"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_parent_id")
                    .table(Alias::new("books"))
                    .col(Alias::new("parent_id"))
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
                    .col(ColumnDef::new(Alias::new("author_id")).integer().null())
                    .col(ColumnDef::new(Alias::new("book_id")).integer().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("shelves_author_id_authors_fkey")
                            .from(Alias::new("shelves"), Alias::new("author_id"))
                            .to(Alias::new("authors"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("shelves_book_id_books_fkey")
                            .from(Alias::new("shelves"), Alias::new("book_id"))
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
                    .name("idx_shelves_label")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_author_id")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("author_id"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_book_id")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("book_id"))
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
vec![Box::new(m20260101_000000_create_authors_table::Migration), Box::new(m20260101_000000_create_books_table::Migration), Box::new(m20260101_000000_create_shelves_table::Migration)]
}
}
pub mod after {
pub mod m20260101_000000_rename_racks_table {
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
                    .table(Alias::new("shelves"), Alias::new("racks"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_racks_label")
                    .table(Alias::new("racks"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "racks", "idx_shelves_label").await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_racks_author_id")
                    .table(Alias::new("racks"))
                    .col(Alias::new("author_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "racks", "idx_shelves_author_id").await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_racks_book_id")
                    .table(Alias::new("racks"))
                    .col(Alias::new("book_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "racks", "idx_shelves_book_id").await?;

        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "racks",
            "shelves_author_id_authors_fkey",
            ForeignKey::create()
                .name("racks_author_id_authors_fkey")
                .from(Alias::new("racks"), Alias::new("author_id"))
                .to(Alias::new("authors"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "racks",
            "shelves_book_id_books_fkey",
            ForeignKey::create()
                .name("racks_book_id_shelves_fkey")
                .from(Alias::new("racks"), Alias::new("book_id"))
                .to(Alias::new("books"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "racks",
            "racks_book_id_shelves_fkey",
            ForeignKey::create()
                .name("shelves_book_id_books_fkey")
                .from(Alias::new("racks"), Alias::new("book_id"))
                .to(Alias::new("books"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "racks",
            "racks_author_id_authors_fkey",
            ForeignKey::create()
                .name("shelves_author_id_authors_fkey")
                .from(Alias::new("racks"), Alias::new("author_id"))
                .to(Alias::new("authors"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_book_id")
                    .table(Alias::new("racks"))
                    .col(Alias::new("book_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "racks", "idx_racks_book_id").await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_author_id")
                    .table(Alias::new("racks"))
                    .col(Alias::new("author_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "racks", "idx_racks_author_id").await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_label")
                    .table(Alias::new("racks"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "racks", "idx_racks_label").await?;

        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("racks"), Alias::new("shelves"))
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

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_author_id")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("author_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "shelves", "idx_books_author_id").await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_parent_id")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("parent_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "shelves", "idx_books_parent_id").await?;

        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "shelves",
            "books_author_id_authors_fkey",
            ForeignKey::create()
                .name("shelves_author_id_authors_fkey")
                .from(Alias::new("shelves"), Alias::new("author_id"))
                .to(Alias::new("authors"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "shelves",
            "books_parent_id_books_fkey",
            ForeignKey::create()
                .name("shelves_parent_id_shelves_fkey")
                .from(Alias::new("shelves"), Alias::new("parent_id"))
                .to(Alias::new("shelves"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "shelves",
            "shelves_parent_id_shelves_fkey",
            ForeignKey::create()
                .name("books_parent_id_books_fkey")
                .from(Alias::new("shelves"), Alias::new("parent_id"))
                .to(Alias::new("shelves"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "shelves",
            "shelves_author_id_authors_fkey",
            ForeignKey::create()
                .name("books_author_id_authors_fkey")
                .from(Alias::new("shelves"), Alias::new("author_id"))
                .to(Alias::new("authors"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_parent_id")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("parent_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "shelves", "idx_shelves_parent_id").await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_author_id")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("author_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::drop_index(manager, "shelves", "idx_shelves_author_id").await?;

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
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_rename_racks_table::Migration), Box::new(m20260101_000000_rename_shelves_table::Migration)]
}
}
pub mod expected {
pub mod m20260101_000000_create_authors_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("authors"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("name")).string().null())
                    .to_owned()
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("authors"))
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
                    .col(ColumnDef::new(Alias::new("parent_id")).integer().null())
                    .col(ColumnDef::new(Alias::new("author_id")).integer().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("shelves_author_id_authors_fkey")
                            .from(Alias::new("shelves"), Alias::new("author_id"))
                            .to(Alias::new("authors"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("shelves_parent_id_shelves_fkey")
                            .from(Alias::new("shelves"), Alias::new("parent_id"))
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
                    .name("idx_shelves_label")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_author_id")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("author_id"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_shelves_parent_id")
                    .table(Alias::new("shelves"))
                    .col(Alias::new("parent_id"))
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
pub mod m20260101_000000_create_racks_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("racks"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("label")).string().null())
                    .col(ColumnDef::new(Alias::new("author_id")).integer().null())
                    .col(ColumnDef::new(Alias::new("book_id")).integer().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("racks_author_id_authors_fkey")
                            .from(Alias::new("racks"), Alias::new("author_id"))
                            .to(Alias::new("authors"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("racks_book_id_shelves_fkey")
                            .from(Alias::new("racks"), Alias::new("book_id"))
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
                    .name("idx_racks_label")
                    .table(Alias::new("racks"))
                    .col(Alias::new("label"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_racks_author_id")
                    .table(Alias::new("racks"))
                    .col(Alias::new("author_id"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_racks_book_id")
                    .table(Alias::new("racks"))
                    .col(Alias::new("book_id"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("racks"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_authors_table::Migration), Box::new(m20260101_000000_create_shelves_table::Migration), Box::new(m20260101_000000_create_racks_table::Migration)]
}
}
}
pub use database as text;
