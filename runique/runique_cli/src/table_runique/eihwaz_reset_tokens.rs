//! The password-reset tokens table, `eihwaz_reset_tokens`.
use sea_orm::DbErr;
use sea_query::{Alias, ColumnDef, ForeignKey, ForeignKeyAction, Table, TableCreateStatement};

use super::table_name::{RESET_TOKENS, USERS};
use crate::utils::user_pk_reference;

/// Generates the `TableCreateStatement` for the `eihwaz_reset_tokens` table.
///
/// Stores **hashed** password-reset tokens (never the raw token) so a DB read leak
/// cannot be replayed. `user_id` is the authoritative target of the reset, derived
/// from the token row — never from a URL/form field.
pub fn create_eihwaz_reset_tokens_table() -> TableCreateStatement {
    let mut user_id_col = user_pk_reference("user_id");
    user_id_col.not_null().unique_key();

    let fk_name = "fk_eihwaz_reset_tokens_eihwaz_users_id";

    Table::create()
        .table(Alias::new(RESET_TOKENS))
        .if_not_exists()
        .col(
            ColumnDef::new(Alias::new("id"))
                .big_integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(
            ColumnDef::new(Alias::new("token_hash"))
                .string()
                .not_null()
                .unique_key(),
        )
        .col(&mut user_id_col)
        .col(
            ColumnDef::new(Alias::new("expires_at"))
                .date_time()
                .not_null(),
        )
        .foreign_key(
            ForeignKey::create()
                .name(fk_name)
                .from(Alias::new(RESET_TOKENS), Alias::new("user_id"))
                .to(Alias::new(USERS), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade),
        )
        .to_owned()
}

/// "Turnkey" migration to create the `eihwaz_reset_tokens` table.
/// To be placed in the `Migrator` `vec!` after `EihwazUsersMigration`.
pub struct EihwazResetTokensMigration;

impl sea_orm_migration::MigrationName for EihwazResetTokensMigration {
    fn name(&self) -> &str {
        "m000000_000005_runique_reset_tokens"
    }
}

#[async_trait::async_trait]
impl sea_orm_migration::MigrationTrait for EihwazResetTokensMigration {
    async fn up(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(create_eihwaz_reset_tokens_table())
            .await
    }

    async fn down(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(Alias::new(RESET_TOKENS))
                    .if_exists()
                    .to_owned(),
            )
            .await
    }
}
