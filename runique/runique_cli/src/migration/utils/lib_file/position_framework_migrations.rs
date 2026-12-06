use super::LibState;

/// The framework's migrations, in the order they must run: those of
/// `runique`, then the command's own, by its full path.
const FRAMEWORK_MIGRATIONS: [&str; 6] = [
    "Box::new(migrations_table::EihwazUsersMigration)",
    "Box::new(migrations_table::EihwazSessionsMigration)",
    "Box::new(migrations_table::AdminTableMigration)",
    "Box::new(migrations_table::EihwazHistoryMigration)",
    "Box::new(migrations_table::EihwazResetTokensMigration)",
    "Box::new(runique_cli::table_runique::eihwaz_migration::EihwazMigrationMigration)",
];

/// Puts the framework's migrations first in `state`, in the order they must
/// run, and takes out the project modules that would create the framework's own
/// tables again.
pub(crate) fn position_framework_migrations(state: &mut LibState) {
    state.uses_migrations_table = true;

    // Tables created by `EihwazUsersMigration` + `EihwazSessionsMigration` + `AdminTableMigration` — to exclude from the vec
    const FRAMEWORK_TABLE_PATTERNS: &[&str] = &[
        "create_eihwaz_users_table",
        "create_eihwaz_groupes_table",
        "create_eihwaz_groupes_droits_table",
        "create_eihwaz_users_groupes_table",
        "create_eihwaz_sessions_table",
        "create_eihwaz_reset_tokens_table",
        "create_eihwaz_history_table",
        "create_eihwaz_migration_table",
    ];

    // Remove existing framework entries/mods (we'll re-inject at the top)
    // and also drop app migrations duplicating framework tables.
    state
        .entries
        .retain(|e| !FRAMEWORK_MIGRATIONS.contains(&e.as_str()));
    state
        .mods
        .retain(|m| !FRAMEWORK_TABLE_PATTERNS.iter().any(|pat| m.contains(pat)));
    state
        .entries
        .splice(0..0, FRAMEWORK_MIGRATIONS.map(String::from));
}
