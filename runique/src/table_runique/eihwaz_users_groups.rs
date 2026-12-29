//! Which account belongs to which group.
use sea_query::{
    Alias, ColumnDef, ForeignKey, ForeignKeyAction, Index, Table, TableCreateStatement,
};

use super::user_pk_reference;

/// Generates the `TableCreateStatement` for the `eihwaz_users_groups` junction table.
pub fn create_eihwaz_users_groups_table() -> TableCreateStatement {
    let fk_name = "fk_eihwaz_users_groups_eihwaz_users_id";

    // user_id must match the type of eihwaz_users.id (BIGINT under big-pk, UUID under pk-uuid),
    // otherwise the FK types are incompatible and creation fails (Postgres is strict).
    let mut user_id_col = user_pk_reference("user_id");
    user_id_col.not_null();

    Table::create()
        .table(Alias::new("eihwaz_users_groups"))
        .if_not_exists()
        .col(&mut user_id_col)
        .col(ColumnDef::new(Alias::new("group_id")).integer().not_null())
        .primary_key(
            Index::create()
                .name("pk_eihwaz_users_groups")
                .col(Alias::new("user_id"))
                .col(Alias::new("group_id")),
        )
        .foreign_key(
            ForeignKey::create()
                .name(fk_name)
                .from(Alias::new("eihwaz_users_groups"), Alias::new("user_id"))
                .to(Alias::new("eihwaz_users"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade),
        )
        .foreign_key(
            ForeignKey::create()
                .name("fk_eihwaz_users_groups_group_id")
                .from(Alias::new("eihwaz_users_groups"), Alias::new("group_id"))
                .to(Alias::new("eihwaz_groups"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade),
        )
        .to_owned()
}
