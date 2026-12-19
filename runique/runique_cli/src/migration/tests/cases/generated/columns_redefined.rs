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
                    .col(ColumnDef::new(Alias::new("title")).string().not_null().default("x"))
                    .col(ColumnDef::new(Alias::new("pages")).integer().not_null().default(1))
                    .col(ColumnDef::new(Alias::new("tome")).integer().null())
                    .col(ColumnDef::new(Alias::new("price")).decimal_len(8, 2).null())
                    .col(ColumnDef::new(Alias::new("code")).string().null().unique_key())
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
vec![Box::new(m20260101_000000_create_books_table::Migration)]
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
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("books"))
                        .modify_column(ColumnDef::new(Alias::new("title")).string().null())
                        .to_owned(),
                )
                .await?;
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("title")).string().default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("title")).string().null().to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("pages")).integer().default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("pages")).big_integer().using(Expr::col(Alias::new("pages")).cast_as(Alias::new("bigint"))))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("pages")).not_null().default(3))
                            .to_owned(),
                    )
                    .await?;
            } else {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("pages")).big_integer().not_null().default(3))
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("pages")).big_integer().not_null().default(3).to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("tome")).integer().default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("tome")).string().using(Expr::col(Alias::new("tome")).cast_as(Alias::new("text"))))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("tome")).null())
                            .to_owned(),
                    )
                    .await?;
            } else {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("tome")).string().null())
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("tome")).string().null().to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("books"))
                        .modify_column(ColumnDef::new(Alias::new("price")).decimal_len(10, 3).null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("price")).decimal_len(10, 3).null().to_owned()],
        )
        .await?;

        runique_cli::migration::runtime::drop_unique(manager, "books", "code").await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("books"))
                        .modify_column(ColumnDef::new(Alias::new("code")).string().null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("code")).string().null().to_owned()],
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("books"))
                        .modify_column(ColumnDef::new(Alias::new("code")).string().null().unique_key())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("code")).string().null().unique_key().to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("books"))
                        .modify_column(ColumnDef::new(Alias::new("price")).decimal_len(8, 2).null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("price")).decimal_len(8, 2).null().to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("tome")).string().default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("tome")).integer().using(Expr::col(Alias::new("tome")).cast_as(Alias::new("integer"))))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("tome")).null())
                            .to_owned(),
                    )
                    .await?;
            } else {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("tome")).integer().null())
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("tome")).integer().null().to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("pages")).big_integer().default(Option::<String>::None))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("pages")).integer().using(Expr::col(Alias::new("pages")).cast_as(Alias::new("integer"))))
                            .to_owned(),
                    )
                    .await?;
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("pages")).not_null().default(1))
                            .to_owned(),
                    )
                    .await?;
            } else {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .modify_column(ColumnDef::new(Alias::new("pages")).integer().not_null().default(1))
                            .to_owned(),
                    )
                    .await?;
            }
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("pages")).integer().not_null().default(1).to_owned()],
        )
        .await?;

        manager
            .get_connection()
            .execute(
                &Query::update()
                    .table(Alias::new("books"))
                    .value(Alias::new("title"), Expr::val("x"))
                    .and_where(Expr::col(Alias::new("title")).is_null())
                    .to_owned(),
            )
            .await?;
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("books"))
                        .modify_column(ColumnDef::new(Alias::new("title")).string().not_null().default("x"))
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "books",
            vec![ColumnDef::new(Alias::new("title")).string().not_null().default("x").to_owned()],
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
                    .col(ColumnDef::new(Alias::new("pages")).big_integer().not_null().default(3))
                    .col(ColumnDef::new(Alias::new("tome")).string().null())
                    .col(ColumnDef::new(Alias::new("price")).decimal_len(10, 3).null())
                    .col(ColumnDef::new(Alias::new("code")).string().null())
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
vec![Box::new(m20260101_000000_create_books_table::Migration)]
}
}
}
pub use database as text;
