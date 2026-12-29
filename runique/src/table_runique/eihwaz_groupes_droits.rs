//! The rights of the groups and of the admin accounts.
use sea_query::{
    Alias, Check, ColumnDef, Expr, ExprTrait, ForeignKey, ForeignKeyAction, Index,
    IndexCreateStatement, Table, TableCreateStatement,
};

use super::user_pk_reference;
use crate::auth::constants::resource_key::FRAMEWORK_KEYS;

/// Name of the `CHECK` "a row belongs to exactly one group or one account".
pub const DROITS_ONE_HOLDER: &str = "eihwaz_groupes_droits_one_holder";

/// Name of the `CHECK` "a group's row never targets a framework table".
pub const DROITS_GROUP_NEVER_FRAMEWORK: &str = "eihwaz_groupes_droits_group_never_framework";

/// Name of the `CHECK` "a column row only reads, creates or updates".
pub const DROITS_COLUMN_ROW_FLAGS: &str = "eihwaz_groupes_droits_column_row_flags";

/// Generates the `TableCreateStatement` for the `eihwaz_groupes_droits` table:
/// the rights of a group (site's tables) or of an admin account, on a whole
/// table (`colonne = ''`) or on one of its columns.
pub fn create_eihwaz_groupes_droits_table() -> TableCreateStatement {
    let flag = |name: &str| {
        ColumnDef::new(Alias::new(name))
            .boolean()
            .not_null()
            .default(false)
            .to_owned()
    };
    let col = |name: &str| Expr::col(Alias::new(name));
    let mut user_id_col = user_pk_reference("user_id");
    user_id_col.null();

    Table::create()
        .table(Alias::new("eihwaz_groupes_droits"))
        .if_not_exists()
        .col(
            ColumnDef::new(Alias::new("id"))
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(ColumnDef::new(Alias::new("groupe_id")).integer().null())
        .col(&mut user_id_col)
        .col(
            ColumnDef::new(Alias::new("resource_key"))
                .string()
                .not_null(),
        )
        .col(
            ColumnDef::new(Alias::new("colonne"))
                .string()
                .not_null()
                .default(""),
        )
        .col(flag("can_create"))
        .col(flag("can_read"))
        .col(flag("can_read_own"))
        .col(flag("can_update"))
        .col(flag("can_update_own"))
        .col(flag("can_delete"))
        .col(flag("can_delete_own"))
        .check(Check::named(
            DROITS_ONE_HOLDER,
            col("groupe_id")
                .is_null()
                .and(col("user_id").is_not_null())
                .or(col("groupe_id").is_not_null().and(col("user_id").is_null())),
        ))
        .check(Check::named(
            DROITS_GROUP_NEVER_FRAMEWORK,
            col("groupe_id")
                .is_null()
                .or(col("resource_key").is_not_in(FRAMEWORK_KEYS.iter().copied())),
        ))
        .check(Check::named(
            DROITS_COLUMN_ROW_FLAGS,
            col("colonne").eq("").or(col("can_read_own")
                .not()
                .and(col("can_update_own").not())
                .and(col("can_delete").not())
                .and(col("can_delete_own").not())),
        ))
        .foreign_key(
            ForeignKey::create()
                .name("fk_eihwaz_groupes_droits_groupe_id")
                .from(Alias::new("eihwaz_groupes_droits"), Alias::new("groupe_id"))
                .to(Alias::new("eihwaz_groupes"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade),
        )
        .foreign_key(
            ForeignKey::create()
                .name("fk_eihwaz_groupes_droits_user_id")
                .from(Alias::new("eihwaz_groupes_droits"), Alias::new("user_id"))
                .to(Alias::new("eihwaz_users"), Alias::new("id"))
                .on_delete(ForeignKeyAction::Cascade),
        )
        .to_owned()
}

/// One row per (group, table, column). NULL `groupe_id`s (account rows) are
/// distinct from each other on the three engines, so they never collide here.
pub fn create_droits_unique_par_groupe() -> IndexCreateStatement {
    Index::create()
        .name("uq_eihwaz_groupes_droits_groupe")
        .table(Alias::new("eihwaz_groupes_droits"))
        .col(Alias::new("groupe_id"))
        .col(Alias::new("resource_key"))
        .col(Alias::new("colonne"))
        .unique()
        .to_owned()
}

/// One row per (account, table, column).
pub fn create_droits_unique_par_compte() -> IndexCreateStatement {
    Index::create()
        .name("uq_eihwaz_groupes_droits_user")
        .table(Alias::new("eihwaz_groupes_droits"))
        .col(Alias::new("user_id"))
        .col(Alias::new("resource_key"))
        .col(Alias::new("colonne"))
        .unique()
        .to_owned()
}
