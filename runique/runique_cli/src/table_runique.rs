//! The command's copy of the framework's own tables: the migrations that
//! create them, their names and their keys, one file per table. `runique` keeps
//! its own, which the projects' `lib.rs` calls: the command doesn't depend on
//! the framework, nor the framework on the command. The tests of `runique`
//! (`tests/migration/test_framework_tables_copy.rs`) compare the copy with the
//! original under each key type, so they can't drift apart; the accounts
//! table's model is copied the same way. `eihwaz_migration` is not a copy: the
//! command's own table, which only the command creates and writes.

mod admin_table;
mod eihwaz_groupes;
mod eihwaz_groupes_droits;
mod eihwaz_history;
mod eihwaz_indexes;
pub mod eihwaz_migration;
mod eihwaz_reset_tokens;
mod eihwaz_sessions;
mod eihwaz_users;
mod eihwaz_users_groupes;
pub mod migrations_table;
pub mod resource_key;
pub mod table_name;

#[cfg(test)]
mod tests;

/// The accounts table (`eihwaz_users`): its name and its columns, as
/// `runique::auth::user` declares them.
pub mod user {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "eihwaz_users")]
    pub struct Model {
        // The key has the type of the project (`i32`, `i64` or a UUID), which
        // the command reads from the project's `Cargo.toml`. It is never
        // decoded through this model: the commands read it as text.
        #[sea_orm(primary_key)]
        pub id: i32,
        pub username: String,
        pub email: String,
        pub password: String,
        pub is_active: bool,
        pub is_dirigeant: bool,
        pub is_admin: bool,
        pub is_superuser: bool,
        pub created_at: Option<chrono::NaiveDateTime>,
        pub updated_at: Option<chrono::NaiveDateTime>,
        pub activated_at: Option<chrono::NaiveDateTime>,
        pub session_version: i32,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
