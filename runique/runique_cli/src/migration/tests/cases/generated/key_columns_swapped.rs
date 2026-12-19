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
                    .col(ColumnDef::new(Alias::new("author_id")).integer().null())
                    .col(ColumnDef::new(Alias::new("editor_id")).integer().null())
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
                            .name("books_editor_id_authors_fkey")
                            .from(Alias::new("books"), Alias::new("editor_id"))
                            .to(Alias::new("authors"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::SetNull)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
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
                    .name("idx_books_editor_id")
                    .table(Alias::new("books"))
                    .col(Alias::new("editor_id"))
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
vec![Box::new(m20260101_000000_create_authors_table::Migration), Box::new(m20260101_000000_create_books_table::Migration)]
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
        runique_cli::migration::runtime::remove_foreign_key(
            manager,
            "books",
            ForeignKey::create()
                .name("books_author_id_authors_fkey")
                .from(Alias::new("books"), Alias::new("author_id"))
                .to(Alias::new("authors"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::remove_foreign_key(
            manager,
            "books",
            ForeignKey::create()
                .name("books_editor_id_authors_fkey")
                .from(Alias::new("books"), Alias::new("editor_id"))
                .to(Alias::new("authors"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_author_id").await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_editor_id").await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("editor_id"), Alias::new("provisional column"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("author_id"), Alias::new("editor_id"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("provisional column"), Alias::new("author_id"))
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
                    .name("idx_books_editor_id")
                    .table(Alias::new("books"))
                    .col(Alias::new("editor_id"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::add_foreign_key(
            manager,
            "books",
            ForeignKey::create()
                .name("books_author_id_authors_fkey")
                .from(Alias::new("books"), Alias::new("author_id"))
                .to(Alias::new("authors"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::add_foreign_key(
            manager,
            "books",
            ForeignKey::create()
                .name("books_editor_id_authors_fkey")
                .from(Alias::new("books"), Alias::new("editor_id"))
                .to(Alias::new("authors"), Alias::new("id"))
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
            "books",
            ForeignKey::create()
                .name("books_editor_id_authors_fkey")
                .from(Alias::new("books"), Alias::new("editor_id"))
                .to(Alias::new("authors"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::remove_foreign_key(
            manager,
            "books",
            ForeignKey::create()
                .name("books_author_id_authors_fkey")
                .from(Alias::new("books"), Alias::new("author_id"))
                .to(Alias::new("authors"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_editor_id").await?;

        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_author_id").await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("author_id"), Alias::new("provisional column"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("editor_id"), Alias::new("author_id"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("books"))
                    .rename_column(Alias::new("provisional column"), Alias::new("editor_id"))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_books_editor_id")
                    .table(Alias::new("books"))
                    .col(Alias::new("editor_id"))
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

        runique_cli::migration::runtime::add_foreign_key(
            manager,
            "books",
            ForeignKey::create()
                .name("books_editor_id_authors_fkey")
                .from(Alias::new("books"), Alias::new("editor_id"))
                .to(Alias::new("authors"), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;

        runique_cli::migration::runtime::add_foreign_key(
            manager,
            "books",
            ForeignKey::create()
                .name("books_author_id_authors_fkey")
                .from(Alias::new("books"), Alias::new("author_id"))
                .to(Alias::new("authors"), Alias::new("id"))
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
vec![Box::new(m20260101_000000_alter_books_table::Migration)]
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
                    .col(ColumnDef::new(Alias::new("author_id")).integer().null())
                    .col(ColumnDef::new(Alias::new("editor_id")).integer().null())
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
                            .name("books_editor_id_authors_fkey")
                            .from(Alias::new("books"), Alias::new("editor_id"))
                            .to(Alias::new("authors"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::SetNull)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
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
                    .name("idx_books_editor_id")
                    .table(Alias::new("books"))
                    .col(Alias::new("editor_id"))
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
vec![Box::new(m20260101_000000_create_authors_table::Migration), Box::new(m20260101_000000_create_books_table::Migration)]
}
}
}
pub use database as text;
