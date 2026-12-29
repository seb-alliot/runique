//! Keys of an existing table.
use std::fs;

use super::{
    super::*,
    dropped_models::{CATEGORIES, MENUS_ALONE, MENUS_IN_CATEGORY},
    renamed_tables::{generated_file, up_and_down},
    test_engines::{TestEngine, nothing_applied, run_on},
    waiting_replaced::{USERS, applied, generated, project},
};
use crate::atomic::tests::TempDir;

// A key added to, or taken off, a table that exists is migrated under every
// engine.
fn a_key_change_on_an_existing_table_is_migrated(engine: &TestEngine) {
    for (before, after, change) in [
        (MENUS_ALONE, MENUS_IN_CATEGORY, "runtime::add_foreign_key("),
        (
            MENUS_IN_CATEGORY,
            MENUS_ALONE,
            "runtime::remove_foreign_key(",
        ),
    ] {
        nothing_applied(engine);
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(format!("{entities}/categorie.rs"), CATEGORIES).unwrap();
        fs::write(format!("{entities}/menu.rs"), before).unwrap();
        run_on(&entities, &path, false, engine).unwrap();
        applied(&entities, &path, engine);
        fs::write(format!("{entities}/menu.rs"), after).unwrap();

        run_on(&entities, &path, true, engine).unwrap();

        let menus = generated_file(&path, "_alter_menus_table.rs");
        assert!(up_and_down(&menus).0.contains(change), "{menus}");
    }
}
on_every_engine!(a_key_change_on_an_existing_table_is_migrated);

// A key on a table created in the run is written with the table: SQLite
// creates it, nothing is refused.
fn a_key_of_a_created_table_passes_under_every_engine(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/categorie.rs"), CATEGORIES).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/menu.rs"), MENUS_IN_CATEGORY).unwrap();

    run_on(&entities, &path, false, engine).unwrap();
    assert!(
        generated(&path)
            .iter()
            .any(|(name, _)| name.ends_with("_create_menus_table.rs"))
    );
}
on_every_engine!(a_key_of_a_created_table_passes_under_every_engine);

// No migration crate behind the folder: `makemigrations` no longer writes
// one, the master refuses, and nothing is created.
fn makemigrations_refuses_a_project_without_its_migration_crate(engine: &TestEngine) {
    let dir = TempDir::new();
    let entities = dir.join("entities");
    fs::create_dir(&entities).unwrap();
    let entities = entities.to_str().unwrap().to_string();
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    let path = dir.join("migration/src").to_str().unwrap().to_string();

    let error = run_on(&entities, &path, false, engine).unwrap_err();
    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::master::error::CRATE_MISSING,
            &[crate::master::crate_dir(&path)]
        )
    );
    assert!(!dir.join("migration").exists());
}
on_every_engine!(makemigrations_refuses_a_project_without_its_migration_crate);
