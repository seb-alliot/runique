//! The command's copy of the framework's own tables: the migrations that
//! create them, their names and their keys, one file per table. `runique` keeps
//! its own, which the projects' `lib.rs` calls: the command doesn't depend on
//! the framework, nor the framework on the command. The tests of `runique`
//! (`tests/migration/test_framework_tables_copy.rs`) compare the copy with the
//! original under each key type, so they can't drift apart; the accounts
//! table's model is copied the same way. `eihwaz_migration` is not a copy: the
//! command's own table, which only the command creates and writes.

mod admin_table;
mod eihwaz_groups;
mod eihwaz_history;
mod eihwaz_indexes;
pub mod eihwaz_migration;
mod eihwaz_reset_tokens;
mod eihwaz_rights;
mod eihwaz_sessions;
mod eihwaz_users;
mod eihwaz_users_groups;
mod framework_migration;
pub mod migrations_table;
pub mod resource_key;
pub mod table_name;

#[cfg(test)]
mod tests;

/// The accounts table (`eihwaz_users`): its name and its columns, as
/// `runique::auth::user` declares them.
pub mod user;
