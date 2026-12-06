//! The command's copy of `runique::auth::migrations_table`: the framework's
//! own tables (accounts, groups, rights, sessions, reset tokens, history),
//! each in its file of `table_runique/`, gathered here under the same path as
//! the original.
pub use super::{
    admin_table::*, eihwaz_groupes::*, eihwaz_groupes_droits::*, eihwaz_history::*,
    eihwaz_reset_tokens::*, eihwaz_sessions::*, eihwaz_users::*, eihwaz_users_groupes::*,
};

/// The names the framework's own migrations are recorded under in
/// `seaql_migrations`: those of `runique`, then the command's own
/// (`eihwaz_migration`), which `runique` doesn't have.
pub const FRAMEWORK_MIGRATION_NAMES: [&str; 6] = [
    "m000000_000001_runique_eihwaz_users",
    "m000000_000002_runique_admin_table",
    "m000000_000003_runique_eihwaz_sessions",
    "m000000_000004_runique_eihwaz_history",
    "m000000_000005_runique_reset_tokens",
    super::eihwaz_migration::EIHWAZ_MIGRATION_NAME,
];

#[cfg(test)]
mod name_tests {
    use sea_orm_migration::MigrationName;

    use super::*;

    // The list and the migrations can't drift apart: each name once, no other.
    #[test]
    fn the_list_holds_the_name_of_each_framework_migration() {
        let mut names = [
            EihwazUsersMigration.name().to_string(),
            AdminTableMigration.name().to_string(),
            EihwazSessionsMigration.name().to_string(),
            EihwazHistoryMigration.name().to_string(),
            EihwazResetTokensMigration.name().to_string(),
            super::super::eihwaz_migration::EihwazMigrationMigration
                .name()
                .to_string(),
        ];
        names.sort();
        assert_eq!(names, FRAMEWORK_MIGRATION_NAMES);
    }
}
