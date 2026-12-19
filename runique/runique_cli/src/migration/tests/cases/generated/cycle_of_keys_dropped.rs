pub mod database {
pub mod before {
pub mod m20260101_000000_create_authors_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let mut table = Table::create();
        table
                    .table(Alias::new("authors"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("name")).string().null())
                    .col(ColumnDef::new(Alias::new("book_id")).integer().null());
        // FK cycle: the target table doesn't exist yet. SQLite takes the key
        // now; Postgres/MySQL get it once the target is created.
        if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Sqlite {
            table.foreign_key(
                ForeignKey::create()
                    .name("authors_book_id_books_fkey")
                    .from(Alias::new("authors"), Alias::new("book_id"))
                    .to(Alias::new("books"), Alias::new("id"))
                    .on_delete(ForeignKeyAction::SetNull)
                    .on_update(ForeignKeyAction::NoAction));
        }
        manager.create_table(table.to_owned()).await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_authors_book_id")
                    .table(Alias::new("authors"))
                    .col(Alias::new("book_id"))
                    .to_owned(),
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
                    .col(ColumnDef::new(Alias::new("title")).string().null())
                    .col(ColumnDef::new(Alias::new("author_id")).integer().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("books_author_id_authors_fkey")
                            .from(Alias::new("books"), Alias::new("author_id"))
                            .to(Alias::new("authors"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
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

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .create_foreign_key(
                    ForeignKey::create()
                        .name("authors_book_id_books_fkey")
                        .from(Alias::new("authors"), Alias::new("book_id"))
                        .to(Alias::new("books"), Alias::new("id"))
                        .on_delete(ForeignKeyAction::SetNull)
                        .on_update(ForeignKeyAction::NoAction)
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .drop_foreign_key(
                    ForeignKey::drop()
                        .table(Alias::new("authors"))
                        .name("authors_book_id_books_fkey")
                        .to_owned(),
                )
                .await?;
        }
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
pub mod m20260101_000000_drop_books_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .drop_foreign_key(
                    ForeignKey::drop()
                        .table(Alias::new("authors"))
                        .name("authors_book_id_books_fkey")
                        .to_owned(),
                )
                .await?;
        }
        manager
            .drop_table(Table::drop()
                .table(Alias::new("books"))
                .if_exists()
                .to_owned())
            .await?;
        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("books"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("title")).string().null())
                    .col(ColumnDef::new(Alias::new("author_id")).integer().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("books_author_id_authors_fkey")
                            .from(Alias::new("books"), Alias::new("author_id"))
                            .to(Alias::new("authors"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade)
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

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .create_foreign_key(
                    ForeignKey::create()
                        .name("authors_book_id_books_fkey")
                        .from(Alias::new("authors"), Alias::new("book_id"))
                        .to(Alias::new("books"), Alias::new("id"))
                        .on_delete(ForeignKeyAction::SetNull)
                        .on_update(ForeignKeyAction::NoAction)
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
}
}
}
pub mod m20260101_000000_drop_authors_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("authors"))
                .if_exists()
                .to_owned())
            .await?;
        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let mut table = Table::create();
        table
                    .table(Alias::new("authors"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("name")).string().null())
                    .col(ColumnDef::new(Alias::new("book_id")).integer().null());
        // FK cycle: the target table doesn't exist yet. SQLite takes the key
        // now; Postgres/MySQL get it once the target is created.
        if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Sqlite {
            table.foreign_key(
                ForeignKey::create()
                    .name("authors_book_id_books_fkey")
                    .from(Alias::new("authors"), Alias::new("book_id"))
                    .to(Alias::new("books"), Alias::new("id"))
                    .on_delete(ForeignKeyAction::SetNull)
                    .on_update(ForeignKeyAction::NoAction));
        }
        manager.create_table(table.to_owned()).await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_authors_book_id")
                    .table(Alias::new("authors"))
                    .col(Alias::new("book_id"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_drop_books_table::Migration), Box::new(m20260101_000000_drop_authors_table::Migration)]
}
}
pub mod expected {
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![]
}
}
}
pub use database as text;
