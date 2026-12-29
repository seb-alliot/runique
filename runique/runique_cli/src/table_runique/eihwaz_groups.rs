//! The groups table, `eihwaz_groups`.
use sea_query::{Alias, ColumnDef, ForeignKey, ForeignKeyAction, Table, TableCreateStatement};

use super::table_name::{GROUPS, USERS};
use crate::utils::user_pk_reference;

/// Generates the `TableCreateStatement` for the `eihwaz_groups` table.
pub fn create_eihwaz_groups_table() -> TableCreateStatement {
    let mut manager_col = user_pk_reference("manager_id");
    manager_col.not_null();
    let mut taken_back_by_col = user_pk_reference("taken_back_by");
    taken_back_by_col.null();

    Table::create()
        .table(Alias::new(GROUPS))
        .if_not_exists()
        .col(
            ColumnDef::new(Alias::new("id"))
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(
            ColumnDef::new(Alias::new("name"))
                .string()
                .not_null()
                .unique_key(),
        )
        .col(
            ColumnDef::new(Alias::new("is_staff"))
                .boolean()
                .not_null()
                .default(false),
        )
        .col(
            ColumnDef::new(Alias::new("is_active"))
                .boolean()
                .not_null()
                .default(true),
        )
        .col(&mut manager_col)
        .col(&mut taken_back_by_col)
        .foreign_key(
            ForeignKey::create()
                .name("fk_eihwaz_groups_manager_id")
                .from(Alias::new(GROUPS), Alias::new("manager_id"))
                .to(Alias::new(USERS), Alias::new("id"))
                .on_delete(ForeignKeyAction::Restrict),
        )
        .foreign_key(
            ForeignKey::create()
                .name("fk_eihwaz_groups_taken_back_by")
                .from(Alias::new(GROUPS), Alias::new("taken_back_by"))
                .to(Alias::new(USERS), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull),
        )
        .to_owned()
}
