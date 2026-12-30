pub mod database {
pub mod before {
pub mod m20260101_000000_create_sites_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("sites"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("country")).string_len(10).not_null())
                    .col(ColumnDef::new(Alias::new("num")).integer().not_null())
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("sites_country_num_uniq")
                    .table(Alias::new("sites"))
                    .col(Alias::new("country"))
                    .col(Alias::new("num"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("sites"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub mod m20260101_000000_create_visits_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("visits"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("country")).string_len(10).not_null())
                    .col(ColumnDef::new(Alias::new("num")).integer().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("visits_country_num_sites_fkey")
                            .from(Alias::new("visits"), Alias::new("country"))
                            .from_col(Alias::new("num"))
                            .to(Alias::new("sites"), Alias::new("country"))
                            .to_col(Alias::new("num"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_visits_country_num")
                    .table(Alias::new("visits"))
                    .col(Alias::new("country"))
                    .col(Alias::new("num"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("visits"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_sites_table::Migration), Box::new(m20260101_000000_create_visits_table::Migration)]
}
}
pub mod after {
pub mod m20260101_000000_rename_places_table {
// runique: renamed table sites
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("sites"), Alias::new("places"))
                    .to_owned(),
            )
            .await?;

        runique_cli::migration::runtime::rename_index(
            manager,
            "places",
            "sites_country_num_uniq",
            Index::create()
                .name("places_country_num_uniq")
                .table(Alias::new("places"))
                .col(Alias::new("country"))
                .col(Alias::new("num"))
                .unique()
                .to_owned(),
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_index(
            manager,
            "places",
            "places_country_num_uniq",
            Index::create()
                .name("sites_country_num_uniq")
                .table(Alias::new("places"))
                .col(Alias::new("country"))
                .col(Alias::new("num"))
                .unique()
                .to_owned(),
        )
        .await?;

        manager
            .rename_table(
                Table::rename()
                    .table(Alias::new("places"), Alias::new("sites"))
                    .to_owned(),
            )
            .await?;
        Ok(())
    }
}
}
pub mod m20260101_000000_alter_visits_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "visits",
            "visits_country_num_sites_fkey",
            ForeignKey::create()
                .name("visits_country_num_places_fkey")
                .from(Alias::new("visits"), Alias::new("country"))
                .from_col(Alias::new("num"))
                .to(Alias::new("places"), Alias::new("country"))
                .to_col(Alias::new("num"))
                .on_delete(ForeignKeyAction::Cascade)
                .on_update(ForeignKeyAction::NoAction)
                .to_owned(),
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        runique_cli::migration::runtime::rename_foreign_key(
            manager,
            "visits",
            "visits_country_num_places_fkey",
            ForeignKey::create()
                .name("visits_country_num_sites_fkey")
                .from(Alias::new("visits"), Alias::new("country"))
                .from_col(Alias::new("num"))
                .to(Alias::new("places"), Alias::new("country"))
                .to_col(Alias::new("num"))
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
vec![Box::new(m20260101_000000_rename_places_table::Migration), Box::new(m20260101_000000_alter_visits_table::Migration)]
}
}
pub mod expected {
pub mod m20260101_000000_create_places_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("places"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("country")).string_len(10).not_null())
                    .col(ColumnDef::new(Alias::new("num")).integer().not_null())
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("places_country_num_uniq")
                    .table(Alias::new("places"))
                    .col(Alias::new("country"))
                    .col(Alias::new("num"))
                    .unique()
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("places"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub mod m20260101_000000_create_visits_table {
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("visits"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("country")).string_len(10).not_null())
                    .col(ColumnDef::new(Alias::new("num")).integer().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("visits_country_num_places_fkey")
                            .from(Alias::new("visits"), Alias::new("country"))
                            .from_col(Alias::new("num"))
                            .to(Alias::new("places"), Alias::new("country"))
                            .to_col(Alias::new("num"))
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::NoAction)
                    )
                    .to_owned()
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_visits_country_num")
                    .table(Alias::new("visits"))
                    .col(Alias::new("country"))
                    .col(Alias::new("num"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop()
                .table(Alias::new("visits"))
                .to_owned())
            .await?;
        Ok(())
}
}
}
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
vec![Box::new(m20260101_000000_create_places_table::Migration), Box::new(m20260101_000000_create_visits_table::Migration)]
}
}
}
pub use database as text;
