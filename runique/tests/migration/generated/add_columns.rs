use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .add_column(ColumnDef::new(Alias::new("pages")).integer().null())
                    .to_owned(),
            )
            .await?;
        manager
            .get_connection()
            .execute(
                &Query::update()
                    .table(Alias::new("rq_req_books"))
                    .value(Alias::new("pages"), Expr::val(7i64))
                    .to_owned(),
            )
            .await?;
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_req_books"))
                        .modify_column(ColumnDef::new(Alias::new("pages")).integer().not_null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_req_books",
            vec![ColumnDef::new(Alias::new("pages")).integer().not_null().to_owned()],
        )
        .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .add_column(ColumnDef::new(Alias::new("price")).decimal_len(6, 2).null())
                    .to_owned(),
            )
            .await?;
        manager
            .get_connection()
            .execute(
                &Query::update()
                    .table(Alias::new("rq_req_books"))
                    .value(Alias::new("price"), Expr::val("12.5".parse::<sea_orm::prelude::Decimal>().map_err(|error| DbErr::Custom(error.to_string()))?))
                    .to_owned(),
            )
            .await?;
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_req_books"))
                        .modify_column(ColumnDef::new(Alias::new("price")).decimal_len(6, 2).not_null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_req_books",
            vec![ColumnDef::new(Alias::new("price")).decimal_len(6, 2).not_null().to_owned()],
        )
        .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .add_column(ColumnDef::new(Alias::new("day")).date().null())
                    .to_owned(),
            )
            .await?;
        manager
            .get_connection()
            .execute(
                &Query::update()
                    .table(Alias::new("rq_req_books"))
                    .value(Alias::new("day"), Expr::val("2026-01-31".parse::<sea_orm::prelude::Date>().map_err(|error| DbErr::Custom(error.to_string()))?))
                    .to_owned(),
            )
            .await?;
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_req_books"))
                        .modify_column(ColumnDef::new(Alias::new("day")).date().not_null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_req_books",
            vec![ColumnDef::new(Alias::new("day")).date().not_null().to_owned()],
        )
        .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .add_column(ColumnDef::new(Alias::new("code")).uuid().null())
                    .to_owned(),
            )
            .await?;
        manager
            .get_connection()
            .execute(
                &Query::update()
                    .table(Alias::new("rq_req_books"))
                    .value(Alias::new("code"), Expr::val("67e55044-10b1-426f-9247-bb680e5fe0c8".parse::<sea_orm::prelude::Uuid>().map_err(|error| DbErr::Custom(error.to_string()))?))
                    .to_owned(),
            )
            .await?;
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_req_books"))
                        .modify_column(ColumnDef::new(Alias::new("code")).uuid().not_null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_req_books",
            vec![ColumnDef::new(Alias::new("code")).uuid().not_null().to_owned()],
        )
        .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .add_column(ColumnDef::new(Alias::new("extras")).json().null())
                    .to_owned(),
            )
            .await?;
        manager
            .get_connection()
            .execute(
                &Query::update()
                    .table(Alias::new("rq_req_books"))
                    .value(Alias::new("extras"), Expr::val("[1,2]".parse::<sea_orm::prelude::Json>().map_err(|error| DbErr::Custom(error.to_string()))?))
                    .to_owned(),
            )
            .await?;
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_req_books"))
                        .modify_column(ColumnDef::new(Alias::new("extras")).json().not_null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_req_books",
            vec![ColumnDef::new(Alias::new("extras")).json().not_null().to_owned()],
        )
        .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .add_column(ColumnDef::new_with_type(Alias::new("mood"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("rq_req_mood").into_iden(), variants: vec![Alias::new("Happy").into_iden(), Alias::new("Sad").into_iden()] } } else { ColumnType::String(Default::default()) }).null())
                    .to_owned(),
            )
            .await?;
        manager
            .get_connection()
            .execute(
                &Query::update()
                    .table(Alias::new("rq_req_books"))
                    .value(Alias::new("mood"), Expr::val("Sad").as_enum(Alias::new("rq_req_mood")))
                    .to_owned(),
            )
            .await?;
        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_req_books"))
                        .modify_column(ColumnDef::new_with_type(Alias::new("mood"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("rq_req_mood").into_iden(), variants: vec![Alias::new("Happy").into_iden(), Alias::new("Sad").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_req_books",
            vec![ColumnDef::new_with_type(Alias::new("mood"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres { ColumnType::Enum { name: Alias::new("rq_req_mood").into_iden(), variants: vec![Alias::new("Happy").into_iden(), Alias::new("Sad").into_iden()] } } else { ColumnType::String(Default::default()) }).not_null().to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_req_books"))
                        .add_column(ColumnDef::new(Alias::new("seen")).date_time().not_null().default(Expr::current_timestamp()))
                        .to_owned(),
                )
                .await?;
        } else {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_req_books"))
                        .add_column(ColumnDef::new(Alias::new("seen")).date_time().null())
                        .to_owned(),
                )
                .await?;
            manager
                .get_connection()
                .execute(
                    &Query::update()
                        .table(Alias::new("rq_req_books"))
                        .value(Alias::new("seen"), Expr::current_timestamp())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_req_books",
            vec![ColumnDef::new(Alias::new("seen")).date_time().not_null().default(Expr::current_timestamp()).to_owned()],
        )
        .await?;

        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_req_books"))
                        .add_column(ColumnDef::new(Alias::new("tag")).string_len(40).null().unique_key())
                        .to_owned(),
                )
                .await?;
        } else {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("rq_req_books"))
                        .add_column(ColumnDef::new(Alias::new("tag")).string_len(40).null())
                        .to_owned(),
                )
                .await?;
        }
        runique_cli::migration::runtime::rebuild_table(
            manager,
            "rq_req_books",
            vec![ColumnDef::new(Alias::new("tag")).string_len(40).null().unique_key().to_owned()],
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .drop_column(Alias::new("tag"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .drop_column(Alias::new("seen"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .drop_column(Alias::new("mood"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .drop_column(Alias::new("extras"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .drop_column(Alias::new("code"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .drop_column(Alias::new("day"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .drop_column(Alias::new("price"))
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("rq_req_books"))
                    .drop_column(Alias::new("pages"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}
