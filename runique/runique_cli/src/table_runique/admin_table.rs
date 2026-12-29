//! The migration that creates the groups, rights, memberships and sessions
//! tables.
use sea_orm::DbErr;
use sea_query::{Alias, Table};

use super::{
    eihwaz_groups::create_eihwaz_groups_table,
    eihwaz_rights::{
        create_eihwaz_rights_table, create_rights_unique_per_account,
        create_rights_unique_per_group,
    },
    eihwaz_sessions::create_eihwaz_sessions_table,
    eihwaz_users_groups::create_eihwaz_users_groups_table,
    table_name::{GROUPS, RIGHTS, SESSIONS, USERS_GROUPS},
};

/// Complete "turnkey" migration to initialize Runique's native RBAC architecture.
/// To be injected directly into the `Migrations::up()` `vec!` after your User table migration.
///
/// It used to create `eihwaz_history` too: [`EihwazHistoryMigration`](super::eihwaz_history::EihwazHistoryMigration) does it now,
/// always injected by `makemigrations`.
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
                    .table(Alias::new(SESSIONS))
                    .if_exists()
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(Alias::new(USERS_GROUPS)).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Alias::new(RIGHTS)).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Alias::new(GROUPS)).to_owned())
            .await?;
        Ok(())
    }
}
