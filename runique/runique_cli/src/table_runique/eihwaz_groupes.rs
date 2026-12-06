//! The groups table, `eihwaz_groupes`.
use sea_query::{Alias, ColumnDef, ForeignKey, ForeignKeyAction, Table, TableCreateStatement};

use super::table_name::{GROUPES, USERS};
use crate::utils::user_pk_reference;

/// Generates the `TableCreateStatement` for the `eihwaz_groupes` table.
pub fn create_eihwaz_groupes_table() -> TableCreateStatement {
    let mut responsable_col = user_pk_reference("responsable_id");
    responsable_col.not_null();
    let mut repris_par_col = user_pk_reference("repris_par");
    repris_par_col.null();

    Table::create()
        .table(Alias::new(GROUPES))
        .if_not_exists()
        .col(
            ColumnDef::new(Alias::new("id"))
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(
            ColumnDef::new(Alias::new("nom"))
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
        .col(&mut responsable_col)
        .col(&mut repris_par_col)
        .foreign_key(
            ForeignKey::create()
                .name("fk_eihwaz_groupes_responsable_id")
                .from(Alias::new(GROUPES), Alias::new("responsable_id"))
                .to(Alias::new(USERS), Alias::new("id"))
                .on_delete(ForeignKeyAction::Restrict),
        )
        .foreign_key(
            ForeignKey::create()
                .name("fk_eihwaz_groupes_repris_par")
                .from(Alias::new(GROUPES), Alias::new("repris_par"))
                .to(Alias::new(USERS), Alias::new("id"))
                .on_delete(ForeignKeyAction::SetNull),
        )
        .to_owned()
}
