//! A run cut short, and a developer who came by before the next one.
use std::{fs, path::Path};

use super::{
    test_engines::{TestEngine, run_on},
    waiting_replaced::assert_interrupted,
    written_batch::migrations_src,
};
use crate::{atomic::tests::TempDir, migration::utils::lib_file::*};

/// A run interrupted once `lib.rs` was replaced and one migration placed.
/// Returns the entities folder, the migrations path and the original `lib.rs`.
fn cut_run(dir: &TempDir) -> (String, String, String) {
    let entities = dir.join("entities");
    fs::create_dir(&entities).unwrap();
    let before = initial_lib();
    let path = migrations_src(dir, Some("// lib.rs with the new migration"));
    fs::write(
        format!("{path}/lib.rs.runique-tmp"),
        "// lib.rs with the new migration",
    )
    .unwrap();
    fs::write(format!("{path}/lib.rs.runique-bak"), &before).unwrap();
    fs::write(format!("{path}/m1_create_shop_table.rs"), "// shop").unwrap();
    fs::write(
        format!("{path}/m1_create_shop_table.rs.runique-tmp"),
        "// shop",
    )
    .unwrap();
    crate::atomic::tests::cut_journal(
        Path::new(&path),
        false,
        &[("m1_create_shop_table.rs", false), ("lib.rs", true)],
        &[],
    );
    (entities.to_str().unwrap().to_string(), path, before)
}

pub(super) fn leftovers(dir: &TempDir) -> Vec<String> {
    dir.entries()
        .into_iter()
        .filter(|entry| entry.contains(".runique-"))
        .collect()
}

// Before the next run, the developer wrote a migration of their own, under a
// name the journal does not know: the run is taken back around it.
fn a_migration_written_by_hand_before_the_repair_is_left_alone(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path, before) = cut_run(&dir);
    fs::write(format!("{path}/m0_by_hand.rs"), "// the developer's").unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), before);
    assert_eq!(
        fs::read_to_string(format!("{path}/m0_by_hand.rs")).unwrap(),
        "// the developer's"
    );
    assert!(!Path::new(&format!("{path}/m1_create_shop_table.rs")).exists());
    assert!(leftovers(&dir).is_empty());
}
on_every_engine!(a_migration_written_by_hand_before_the_repair_is_left_alone);

// The developer edited `lib.rs` after the cut: it is neither what the run was
// writing nor what the backup holds. The command stops, names it, and has
// changed nothing: choosing between the two is the developer's call.
fn a_lib_edited_by_hand_after_the_cut_stops_the_command(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path, before) = cut_run(&dir);
    fs::write(lib_path(&path), "// edited by hand").unwrap();
    let on_disk = dir.entries();

    let error = run_on(&entities, &path, false, engine).unwrap_err();

    assert_interrupted(&error, &path);
    assert!(format!("{error:#}").contains("lib.rs"), "{error:#}");
    assert_eq!(
        fs::read_to_string(lib_path(&path)).unwrap(),
        "// edited by hand"
    );
    assert_eq!(
        fs::read_to_string(format!("{path}/lib.rs.runique-bak")).unwrap(),
        before
    );
    assert!(Path::new(&format!("{path}/m1_create_shop_table.rs")).exists());
    assert_eq!(dir.entries(), on_disk);
}
on_every_engine!(a_lib_edited_by_hand_after_the_cut_stops_the_command);

// A first repair stopped on the edited `lib.rs`; the journal is still there.
// The developer drops their edit and writes a migration by hand, then runs the
// command again: the repair starts over, and goes around the new file.
fn a_file_added_between_two_repairs_is_left_alone(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path, before) = cut_run(&dir);
    fs::write(lib_path(&path), "// edited by hand").unwrap();
    let error = run_on(&entities, &path, false, engine).unwrap_err();
    assert_interrupted(&error, &path);
    assert!(Path::new(&format!("{path}/.runique-journal")).exists());

    fs::remove_file(lib_path(&path)).unwrap();
    fs::write(format!("{path}/m0_by_hand.rs"), "// the developer's").unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), before);
    assert_eq!(
        fs::read_to_string(format!("{path}/m0_by_hand.rs")).unwrap(),
        "// the developer's"
    );
    assert!(!Path::new(&format!("{path}/m1_create_shop_table.rs")).exists());
    assert!(leftovers(&dir).is_empty());
}
on_every_engine!(a_file_added_between_two_repairs_is_left_alone);

// The developer put a file in the snapshots folder the cut run had created:
// that folder can't be taken away with the rest, so nothing is.
fn a_file_added_in_a_folder_the_run_created_stops_the_command(engine: &TestEngine) {
    let dir = TempDir::new();
    let entities = dir.join("entities");
    fs::create_dir(&entities).unwrap();
    let path = migrations_src(&dir, Some(&initial_lib()));
    fs::create_dir(format!("{path}/snapshots")).unwrap();
    fs::write(
        format!("{path}/snapshots/shop.rs.runique-tmp"),
        "// snapshot",
    )
    .unwrap();
    fs::write(format!("{path}/snapshots/notes.md"), "the developer's").unwrap();
    crate::atomic::tests::cut_journal(
        Path::new(&path),
        false,
        &[("snapshots/shop.rs", false)],
        &["snapshots"],
    );
    let on_disk = dir.entries();

    let error = run_on(entities.to_str().unwrap(), &path, false, engine).unwrap_err();

    assert_interrupted(&error, &path);
    assert!(format!("{error:#}").contains("notes.md"), "{error:#}");
    assert_eq!(dir.entries(), on_disk);
}
on_every_engine!(a_file_added_in_a_folder_the_run_created_stops_the_command);
