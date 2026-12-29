//! The migration creating the groups, the rights, the memberships and the sessions.
use sea_orm::DbErr;
use sea_query::{Alias, Table};

use super::{
    create_eihwaz_groups_table, create_eihwaz_rights_table, create_eihwaz_sessions_table,
    create_eihwaz_users_groups_table, create_rights_unique_per_account,
    create_rights_unique_per_group,
};

/// Complete "turnkey" migration to initialize Runique's native RBAC architecture.
/// To be injected directly into the `Migrations::up()` `vec!` after your User table migration.
///
/// It used to create `eihwaz_history` too:
/// [`EihwazHistoryMigration`](super::EihwazHistoryMigration) does it now, always
/// injected by `makemigrations`.
/// The name below is recorded in every existing database: never change it.
pub struct AdminTableMigration;

impl sea_orm_migration::MigrationName for AdminTableMigration {
    fn name(&self) -> &str {
        "m000000_000002_runique_admin_table"
    }
}

#[async_trait::async_trait]
impl sea_orm_migration::MigrationTrait for AdminTableMigration {
    async fn up(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager.create_table(create_eihwaz_groups_table()).await?;
        manager.create_table(create_eihwaz_rights_table()).await?;
        manager
            .create_index(create_rights_unique_per_group())
            .await?;
        manager
            .create_index(create_rights_unique_per_account())
            .await?;
        manager
            .create_table(create_eihwaz_users_groups_table())
            .await?;
        manager.create_table(create_eihwaz_sessions_table()).await?;
        Ok(())
    }

    async fn down(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(Alias::new("eihwaz_sessions"))
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(
                Table::drop()
                    .table(Alias::new("eihwaz_users_groups"))
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(Alias::new("eihwaz_rights")).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Alias::new("eihwaz_groups")).to_owned())
            .await?;
        Ok(())
    }
}
