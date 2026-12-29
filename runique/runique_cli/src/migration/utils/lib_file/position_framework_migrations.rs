use super::LibState;

/// The framework's migrations, in the order they must run: those of
/// `runique`, then the command's own, by its full path.
const FRAMEWORK_MIGRATIONS: [&str; 7] = [
    "Box::new(migrations_table::EihwazUsersMigration)",
    "Box::new(migrations_table::EihwazSessionsMigration)",
    "Box::new(migrations_table::AdminTableMigration)",
    "Box::new(migrations_table::EihwazHistoryMigration)",
    "Box::new(migrations_table::EihwazResetTokensMigration)",
    "Box::new(migrations_table::EihwazIndexesMigration)",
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
        "create_eihwaz_groups_table",
        "create_eihwaz_rights_table",
        "create_eihwaz_users_groups_table",
        // Their names up to 4.0: modules written then still carry them.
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

#[cfg(test)]
mod tests {
    use super::*;

    fn own(name: &str) -> String {
        format!("Box::new({name}::Migration)")
    }

    // Each module that creates a framework table again goes, the migration
    // of `eihwaz_migration` among them; the project's own stays, and so does
    // a module that only has a framework name in part of its own.
    #[test]
    fn the_modules_of_the_framework_tables_go_and_the_others_stay() {
        let mut state = LibState {
            uses_migrations_table: false,
            mods: [
                "m1_create_eihwaz_users_table",
                "m2_create_eihwaz_groups_table",
                "m3_create_eihwaz_rights_table",
                "m4_create_eihwaz_users_groups_table",
                "m5_create_eihwaz_sessions_table",
                "m6_create_eihwaz_reset_tokens_table",
                "m7_create_eihwaz_history_table",
                "m8_create_eihwaz_migration_table",
                "m2_create_eihwaz_groupes_table",
                "m3_create_eihwaz_groupes_droits_table",
                "m4_create_eihwaz_users_groupes_table",
                "m9_create_notes_table",
                "m10_create_eihwaz_notes_table",
            ]
            .map(String::from)
            .to_vec(),
            entries: Vec::new(),
        };

        position_framework_migrations(&mut state);

        assert!(state.uses_migrations_table);
        assert_eq!(
            state.mods,
            ["m9_create_notes_table", "m10_create_eihwaz_notes_table"]
        );
    }

    // The framework's migrations come first, in their order, once each: the
    // ones already there, wherever they were, are taken out and put back at
    // the head; the project's own keep their order after them.
    #[test]
    fn the_framework_entries_head_the_list_once_each() {
        let mut state = LibState {
            uses_migrations_table: false,
            mods: Vec::new(),
            entries: vec![
                own("m9_create_notes_table"),
                FRAMEWORK_MIGRATIONS[6].to_string(),
                own("m10_create_posts_table"),
                FRAMEWORK_MIGRATIONS[0].to_string(),
            ],
        };

        position_framework_migrations(&mut state);

        let mut expected: Vec<String> = FRAMEWORK_MIGRATIONS.map(String::from).to_vec();
        expected.extend([own("m9_create_notes_table"), own("m10_create_posts_table")]);
        assert_eq!(state.entries, expected);
        assert_eq!(
            state.entries.last().map(String::as_str),
            Some("Box::new(m10_create_posts_table::Migration)")
        );
        assert!(state.entries[6].ends_with("eihwaz_migration::EihwazMigrationMigration)"));
    }
}
