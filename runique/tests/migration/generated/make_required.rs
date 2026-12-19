use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute(
                &Query::update()
                    .table(Alias::new("rq_null_books"))
                    .value(Alias::new("pages"), Expr::val(7i64))
                    .and_where(Expr::col(Alias::new("pages")).is_null())
                    .to_owned(),
            )
            .await?;
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_null_books"))
                        .modify_column(ColumnDef::new(Alias::new("pages")).integer().not_null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_null_books",
            vec![ColumnDef::new(Alias::new("pages")).integer().not_null().to_owned()],
        )
        .await?;

        manager
            .get_connection()
            .execute(
                &Query::update()
                    .table(Alias::new("rq_null_books"))
                    .value(Alias::new("day"), Expr::val("2026-01-31".parse::<sea_orm::prelude::Date>().map_err(|error| DbErr::Custom(error.to_string()))?))
                    .and_where(Expr::col(Alias::new("day")).is_null())
                    .to_owned(),
            )
            .await?;
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_null_books"))
                        .modify_column(ColumnDef::new(Alias::new("day")).date().not_null().default("2026-01-31"))
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_null_books",
            vec![ColumnDef::new(Alias::new("day")).date().not_null().default("2026-01-31").to_owned()],
        )
        .await?;

        manager
            .get_connection()
            .execute(
                &Query::update()
                    .table(Alias::new("rq_null_books"))
                    .value(Alias::new("mood"), Expr::val("Sad").as_enum(Alias::new("rq_null_mood")))
                    .and_where(Expr::col(Alias::new("mood")).is_null())
                    .to_owned(),
            )
            .await?;
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_null_books"))
                        .modify_column(ColumnDef::new_with_type(Alias::new("mood"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("rq_null_mood").into_iden(), variants: vec![Alias::new("Happy").into_iden(), Alias::new("Sad").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().default("Sad"))
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_null_books",
            vec![ColumnDef::new_with_type(Alias::new("mood"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("rq_null_mood").into_iden(), variants: vec![Alias::new("Happy").into_iden(), Alias::new("Sad").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().default("Sad").to_owned()],
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_null_books"))
                        .modify_column(ColumnDef::new_with_type(Alias::new("mood"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("rq_null_mood").into_iden(), variants: vec![Alias::new("Happy").into_iden(), Alias::new("Sad").into_iden()] } } else { ColumnType::String(Default::default()) }).null().default("Sad"))
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_null_books",
            vec![ColumnDef::new_with_type(Alias::new("mood"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("rq_null_mood").into_iden(), variants: vec![Alias::new("Happy").into_iden(), Alias::new("Sad").into_iden()] } } else { ColumnType::String(Default::default()) }).null().default("Sad").to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_null_books"))
                        .modify_column(ColumnDef::new(Alias::new("day")).date().null().default("2026-01-31"))
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_null_books",
            vec![ColumnDef::new(Alias::new("day")).date().null().default("2026-01-31").to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_null_books"))
                        .modify_column(ColumnDef::new(Alias::new("pages")).integer().null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_null_books",
            vec![ColumnDef::new(Alias::new("pages")).integer().null().to_owned()],
        )
        .await?;
        Ok(())
    }
}
