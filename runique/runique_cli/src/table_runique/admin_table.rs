//! The migration that creates the groups, rights, memberships and sessions
//! tables.
use sea_orm::DbErr;
use sea_query::{Alias, Table};

use super::{
    eihwaz_groupes::create_eihwaz_groupes_table,
    eihwaz_groupes_droits::{
        create_droits_unique_par_compte, create_droits_unique_par_groupe,
        create_eihwaz_groupes_droits_table,
    },
    eihwaz_sessions::create_eihwaz_sessions_table,
    eihwaz_users_groupes::create_eihwaz_users_groupes_table,
    table_name::{GROUPES, GROUPES_DROITS, SESSIONS, USERS_GROUPES},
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
        manager.create_table(create_eihwaz_groupes_table()).await?;
        manager
            .create_table(create_eihwaz_groupes_droits_table())
            .await?;
        manager
            .create_index(create_droits_unique_par_groupe())
            .await?;
        manager
            .create_index(create_droits_unique_par_compte())
            .await?;
        manager
            .create_table(create_eihwaz_users_groupes_table())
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
            .drop_table(Table::drop().table(Alias::new(USERS_GROUPES)).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Alias::new(GROUPES_DROITS)).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Alias::new(GROUPES)).to_owned())
            .await?;
        Ok(())
    }
}
