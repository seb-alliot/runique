//! What each account did in the admin and through `save_as`.
use sea_orm::DbErr;
use sea_query::{Alias, ColumnDef, Index, IndexCreateStatement, Table, TableCreateStatement};

use super::user_pk_reference;

// The history: written by `save_as` (admin or not). Once a database has
// applied it, SeaORM wants it in the `Migrator` for good.

/// Generates the `TableCreateStatement` for the `eihwaz_history` table.
///
/// `user_id` **deliberately has no FK** to the user table: the audit trail must
/// survive a user's deletion (a CASCADE FK would erase the history of their
/// actions). `username` is denormalized to keep a readable trace even after
/// deletion. Don't "fix" this by adding a CASCADE FK.
pub fn create_eihwaz_history_table() -> TableCreateStatement {
    let mut user_id_col = user_pk_reference("user_id");
    user_id_col.not_null();

    Table::create()
        .table(Alias::new("eihwaz_history"))
        .if_not_exists()
        .col(
            ColumnDef::new(Alias::new("id"))
                .big_integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(
            ColumnDef::new(Alias::new("resource_key"))
                .string()
                .not_null(),
        )
        .col(ColumnDef::new(Alias::new("object_pk")).string().not_null())
        .col(
            ColumnDef::new(Alias::new("object_repr"))
                .string()
                .not_null(),
        )
        .col(ColumnDef::new(Alias::new("action")).string().not_null())
        .col(&mut user_id_col)
        .col(ColumnDef::new(Alias::new("username")).string().not_null())
        .col(
            ColumnDef::new(Alias::new("created_at"))
                .date_time()
                .not_null(),
        )
        .col(ColumnDef::new(Alias::new("summary")).text().null())
        .col(ColumnDef::new(Alias::new("batch_id")).string().null())
        .to_owned()
}

/// One row's history: `(resource_key, object_pk)`.
pub fn create_history_index_object() -> IndexCreateStatement {
    Index::create()
        .name("idx_eihwaz_history_object")
        .table(Alias::new("eihwaz_history"))
        .col(Alias::new("resource_key"))
        .col(Alias::new("object_pk"))
        .to_owned()
}

/// One account's actions.
pub fn create_history_index_user() -> IndexCreateStatement {
    Index::create()
        .name("idx_eihwaz_history_user")
        .table(Alias::new("eihwaz_history"))
        .col(Alias::new("user_id"))
        .to_owned()
}

/// "Turnkey" migration to create the `eihwaz_history` table.
pub struct EihwazHistoryMigration;

impl sea_orm_migration::MigrationName for EihwazHistoryMigration {
    fn name(&self) -> &str {
        "m000000_000004_runique_eihwaz_history"
    }
}

#[async_trait::async_trait]
impl sea_orm_migration::MigrationTrait for EihwazHistoryMigration {
    async fn up(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager.create_table(create_eihwaz_history_table()).await?;
        manager.create_index(create_history_index_object()).await?;
        manager.create_index(create_history_index_user()).await
    }

    async fn down(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Alias::new("eihwaz_history")).to_owned())
            .await
    }
}
