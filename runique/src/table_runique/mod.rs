//! The framework's own tables, one file per table: accounts, groups, rights,
//! sessions, history, reset tokens. Needed with or without the admin, and
//! usable by developers in their own `up` migrations.
mod admin_table;
mod eihwaz_groupes;
mod eihwaz_groupes_droits;
mod eihwaz_history;
mod eihwaz_indexes;
mod eihwaz_reset_tokens;
mod eihwaz_sessions;
mod eihwaz_users;
mod eihwaz_users_groupes;

pub use admin_table::AdminTableMigration;
pub use eihwaz_groupes::create_eihwaz_groupes_table;
pub use eihwaz_groupes_droits::{
    DROITS_COLUMN_ROW_FLAGS, DROITS_GROUP_NEVER_FRAMEWORK, DROITS_ONE_HOLDER,
    create_droits_unique_par_compte, create_droits_unique_par_groupe,
    create_eihwaz_groupes_droits_table,
};
pub use eihwaz_history::{
    EihwazHistoryMigration, create_eihwaz_history_table, create_history_index_object,
    create_history_index_user,
};
pub use eihwaz_indexes::{
    EihwazIndexesMigration, create_framework_fk_indexes, create_reset_tokens_index_expires,
    uncovered_fk_columns,
};
pub use eihwaz_reset_tokens::{EihwazResetTokensMigration, create_eihwaz_reset_tokens_table};
pub use eihwaz_sessions::{EihwazSessionsMigration, create_eihwaz_sessions_table};
pub use eihwaz_users::{
    ACTIVE_NEEDS_ACTIVATION, EihwazUsersMigration, ONE_RANK_AT_MOST, create_eihwaz_users_table,
};
pub use eihwaz_users_groupes::create_eihwaz_users_groupes_table;
use sea_query::{Alias, ColumnDef};

/// The names the framework's own migrations are recorded under in
/// `seaql_migrations`.
pub const FRAMEWORK_MIGRATION_NAMES: [&str; 6] = [
    "m000000_000001_runique_eihwaz_users",
    "m000000_000002_runique_admin_table",
    "m000000_000003_runique_eihwaz_sessions",
    "m000000_000004_runique_eihwaz_history",
    "m000000_000005_runique_reset_tokens",
    "m000000_000007_runique_eihwaz_indexes",
];

/// A column pointing at `eihwaz_users.id`, of the same type: a FK of another
/// type fails on Postgres.
fn user_pk_reference(name: &str) -> ColumnDef {
    let mut col = ColumnDef::new(Alias::new(name));
    #[cfg(feature = "pk-uuid")]
    col.uuid();
    #[cfg(feature = "pk-string")]
    col.string();
    #[cfg(feature = "big-pk")]
    col.big_integer();
    #[cfg(not(any(feature = "big-pk", feature = "pk-uuid", feature = "pk-string")))]
    col.integer();
    col
}

#[cfg(test)]
#[path = "tests/table_runique.rs"]
mod name_tests;
