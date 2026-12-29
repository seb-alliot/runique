//! A folder named like a `.rs` file, where Runique reads files.
use std::{fs, path::Path};

use super::{
    super::*,
    removed_extend_block::{
        PROFILE, PROFILE_BIO, PROFILE_EMPTY, TEAM, dropped_by_extensions, extended_project,
    },
    test_engines::{TestEngine, run_on, shown_in},
    waiting_replaced::{USERS, applied, assert_needs_force, everything, generated, project},
    written_batch::migrations_src,
};
use crate::{
    atomic::tests::TempDir,
    migration::{builder_data::read::collect_data::snapshots::*, utils::lib_file::*},
};

// Among the entities: the command stops by the folder's name, with or
// without `--force`, and writes nothing, the models around it included.
fn a_folder_named_like_a_model_file_stops_the_command(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::create_dir(format!("{entities}/archive.rs")).unwrap();
    let before = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine)
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            tf(
                runique_i18n::keys::cli::makemigrations::error::FOLDER_NAMED_RS,
                &[shown_in(&entities, "archive.rs")]
            ),
            "force: {force}"
        );
        assert_eq!(everything(&dir), before, "force: {force}");
    }

    // Renamed: the model beside it is migrated.
    fs::rename(
        format!("{entities}/archive.rs"),
        format!("{entities}/archive"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);
}
on_every_engine!(a_folder_named_like_a_model_file_stops_the_command);

// Among the snapshots, of the models or of the extensions: refused the same.
#[test]
fn a_folder_named_like_a_snapshot_stops_the_reading() {
    for extension in [false, true] {
        let dir = TempDir::new();
        let path = migrations_src(&dir, None);
        let folder = if extension {
            extend_snapshot_dir(&path)
        } else {
            snapshot_dir(&path)
        };
        fs::create_dir_all(format!("{folder}/gone.rs")).unwrap();

        let error = read_all(&path).unwrap_err().to_string();

        assert!(error.contains("gone.rs"), "{error}");
    }
}

// No snapshot folder yet is a new project, not an error.
#[test]
fn a_project_without_snapshots_reads_none() {
    let dir = TempDir::new();
    let path = migrations_src(&dir, None);
    assert!(read_all(&path).unwrap().is_empty());
}

// Blocks on one table, in several files: their columns come in the order of
// the file names, the same on every machine.
#[test]
fn the_blocks_of_a_table_are_read_in_the_order_of_their_files() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    for (file, field) in [
        ("zebra.rs", "last"),
        ("alpha.rs", "first"),
        ("mango.rs", "middle"),
    ] {
        fs::write(
            format!("{entities}/{file}"),
            format!(r#"extend! {{ table: "eihwaz_users", fields: {{ {field}: text }} }}"#),
        )
        .unwrap();
    }

    let merged = merge_extend_schemas(scan_extend_blocks(&entities).unwrap());

    assert_eq!(merged.len(), 1);
    let columns: Vec<&str> = merged[0].columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(columns, ["first", "middle", "last"]);
}

// The block is the only one of the project and it is gone: every column it
// added is to drop. Refused without `--force`, nothing written.
fn a_removed_block_drops_its_columns_and_is_refused_without_force(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE)], engine);
    assert!(
        dropped_by_extensions(&entities, &path).is_empty(),
        "applied"
    );

    fs::remove_file(format!("{entities}/profile.rs")).unwrap();
    let before = everything(&dir);

    assert_eq!(
        dropped_by_extensions(&entities, &path),
        [(
            "eihwaz_users".to_string(),
            vec!["bio".to_string(), "website".to_string()]
        )]
    );
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_removed_block_drops_its_columns_and_is_refused_without_force);

// With `--force`: one migration, the snapshot stays until it is applied,
// then goes; after that the project has nothing left to migrate.
fn a_forced_block_removal_takes_its_snapshot_away_once_applied(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE)], engine);
    let snapshot = extend_snapshot_file_path(&path, "eihwaz_users");
    assert!(Path::new(&snapshot).exists());
    fs::remove_file(format!("{entities}/profile.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 1, "{files:?}");
    let removal = &files[0];
    assert!(removal.0.ends_with("_extend_eihwaz_users_table.rs"));
    assert!(has_marker(&removal.1, WAIT_MIGRATION));
    assert!(removal.1.contains("bio") && removal.1.contains("website"));
    assert!(Path::new(&snapshot).exists(), "not applied yet");

    // Run again before applying: not a file moves.
    let waiting = everything(&dir);
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(everything(&dir), waiting);

    applied(&entities, &path, engine);
    assert!(!Path::new(&snapshot).exists());
    assert!(!crate::atomic::interrupted(Path::new(&path)));

    let settled = everything(&dir);
    for force in [false, true] {
        run_on(&entities, &path, force, engine).unwrap();
        assert_eq!(everything(&dir), settled, "force: {force}");
    }
}
on_every_engine!(a_forced_block_removal_takes_its_snapshot_away_once_applied);

// A block kept without a field is a block removed: same columns to drop,
// and no snapshot describing nothing once applied.
fn a_block_left_without_a_field_is_treated_as_removed(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE)], engine);
    fs::write(format!("{entities}/profile.rs"), PROFILE_EMPTY).unwrap();

    assert_eq!(
        dropped_by_extensions(&entities, &path),
        [(
            "eihwaz_users".to_string(),
            vec!["bio".to_string(), "website".to_string()]
        )]
    );
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    run_on(&entities, &path, true, engine).unwrap();
    applied(&entities, &path, engine);

    assert!(!Path::new(&extend_snapshot_file_path(&path, "eihwaz_users")).exists());
    let settled = everything(&dir);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), settled);
}
on_every_engine!(a_block_left_without_a_field_is_treated_as_removed);

// The other side: a block that keeps a field keeps its snapshot, rewritten
// with what is left.
fn a_block_that_keeps_a_field_keeps_its_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE)], engine);
    fs::write(format!("{entities}/profile.rs"), PROFILE_BIO).unwrap();

    assert_eq!(
        dropped_by_extensions(&entities, &path),
        [("eihwaz_users".to_string(), vec!["website".to_string()])]
    );
    run_on(&entities, &path, true, engine).unwrap();
    applied(&entities, &path, engine);

    let snapshot = fs::read_to_string(extend_snapshot_file_path(&path, "eihwaz_users")).unwrap();
    assert!(
        snapshot.contains("bio") && !snapshot.contains("website"),
        "{snapshot}"
    );
    assert!(dropped_by_extensions(&entities, &path).is_empty());
}
on_every_engine!(a_block_that_keeps_a_field_keeps_its_snapshot);

// Two tables extended, one block removed: only its columns go, and the
// other table keeps its block, its columns and its snapshot.
fn only_the_removed_block_loses_its_columns(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) =
        extended_project(&dir, &[("profile.rs", PROFILE), ("team.rs", TEAM)], engine);
    let team = fs::read_to_string(extend_snapshot_file_path(&path, "eihwaz_groupes")).unwrap();
    fs::remove_file(format!("{entities}/profile.rs")).unwrap();

    assert_eq!(
        dropped_by_extensions(&entities, &path),
        [(
            "eihwaz_users".to_string(),
            vec!["bio".to_string(), "website".to_string()]
        )]
    );
    run_on(&entities, &path, true, engine).unwrap();
    applied(&entities, &path, engine);

    assert!(!Path::new(&extend_snapshot_file_path(&path, "eihwaz_users")).exists());
    assert_eq!(
        fs::read_to_string(extend_snapshot_file_path(&path, "eihwaz_groupes")).unwrap(),
        team
    );
}
on_every_engine!(only_the_removed_block_loses_its_columns);

// The block put back before its removal is applied: the removal leaves.
fn a_block_added_again_before_applying_takes_its_removal_away(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE)], engine);
    let before = (generated(&path), lib_modules(&path).unwrap());
    fs::remove_file(format!("{entities}/profile.rs")).unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);
    assert!(
        fs::read_to_string(lib_path(&path))
            .unwrap()
            .contains("_extend_eihwaz_users_table")
    );

    fs::write(format!("{entities}/profile.rs"), PROFILE).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!((generated(&path), lib_modules(&path).unwrap()), before);
}
on_every_engine!(a_block_added_again_before_applying_takes_its_removal_away);
