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
                    .col(ColumnDef::new(Alias::new("title")).string().null())
                    .col(ColumnDef::new(Alias::new("author_id")).big_integer().null())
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
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("author_id")).big_integer().default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("author_id")).integer().using(Expr::col(Alias::new("author_id")).cast_as(Alias::new("integer"))))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("author_id")).null())
                            .to_owned(),
                    )
                    .await?;
            } else {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("author_id")).integer().null())
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("author_id")).integer().null().to_owned()],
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

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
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

        runique_cli::migration::runtime::drop_index(manager, "books", "idx_books_author_id").await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("author_id")).integer().default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("author_id")).big_integer().using(Expr::col(Alias::new("author_id")).cast_as(Alias::new("bigint"))))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("author_id")).null())
                            .to_owned(),
                    )
                    .await?;
            } else {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("author_id")).big_integer().null())
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("author_id")).big_integer().null().to_owned()],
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
