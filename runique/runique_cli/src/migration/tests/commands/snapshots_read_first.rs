//! Every snapshot is read before anything is computed.
use std::fs;

use super::{
    super::*,
    plan_helpers::schema,
    test_engines::{TestEngine, run_on, shown_snapshot},
    written_batch::migrations_src,
};
use crate::{
    atomic::tests::TempDir,
    migration::{
        builder_data::read::collect_data::snapshots::*, up::apply::prepare::extend_snapshot_content,
    },
};

/// A `migration/src` whose `snapshots/` holds `files` (path under it, content;
/// a table's alone goes to `snapshots/tables/`, as `shown_snapshot` shows it).
pub(super) fn with_snapshots(dir: &TempDir, files: &[(&str, &str)]) -> String {
    let path = migrations_src(dir, None);
    for (name, content) in files {
        let file = if name.contains('/') {
            dir.join("src/snapshots").join(name)
        } else {
            dir.join("src/snapshots/tables").join(name)
        };
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    }
    path
}

#[test]
fn both_folders_are_read_and_the_model_tables_returned() {
    let dir = TempDir::new();
    let (menus, users) = (schema("menus", &[]), schema("eihwaz_users", &[]));
    let path = with_snapshots(
        &dir,
        &[
            ("menus.rs", &generate_snapshot_file(&menus)),
            ("runique/eihwaz_users.rs", &extend_snapshot_content(&users)),
        ],
    );

    let mut tables: Vec<String> = read_all(&path)
        .unwrap()
        .into_iter()
        .map(|s| s.table_name)
        .collect();
    tables.sort();
    // The extension is checked like the rest (see the refusals below), but
    // only the tables Runique migrated for a model come back.
    assert_eq!(tables, ["menus"]);
}

#[test]
fn without_a_snapshot_folder_nothing_is_read() {
    let dir = TempDir::new();
    assert!(read_all(&migrations_src(&dir, None)).unwrap().is_empty());
}

#[test]
fn a_file_that_is_not_rust_is_ignored() {
    let dir = TempDir::new();
    let path = with_snapshots(&dir, &[("notes.md", "not a snapshot"), ("menus.txt", "{")]);
    assert!(read_all(&path).unwrap().is_empty());
}

// Not Rust at all, or Rust that describes no table: the same refusal, in
// either folder, naming the file.
#[test]
fn an_unreadable_snapshot_is_refused_by_its_path() {
    for (name, content) in [
        ("menus.rs", "fn broken( {"),
        ("menus.rs", "fn main() {}"),
        ("runique/eihwaz_users.rs", "fn main() {}"),
    ] {
        let dir = TempDir::new();
        let path = with_snapshots(&dir, &[(name, content)]);
        let shown = shown_snapshot(&path, name);

        assert_eq!(
            read_all(&path).unwrap_err().to_string(),
            tf(
                runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_UNREADABLE,
                &[shown]
            ),
            "{name}: {content}"
        );
    }
}

#[test]
fn a_snapshot_named_after_another_table_is_refused() {
    let dir = TempDir::new();
    let path = with_snapshots(
        &dir,
        &[("menus.rs", &generate_snapshot_file(&schema("plats", &[])))],
    );
    let shown = shown_snapshot(&path, "menus.rs");

    assert_eq!(
        read_all(&path).unwrap_err().to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_MISNAMED,
            &[shown.as_str(), "plats"]
        )
    );
}

// The whole command: a bad snapshot of a table no model describes stops it
// before anything is written.
fn the_command_stops_on_a_bad_snapshot_and_writes_nothing(engine: &TestEngine) {
    let dir = TempDir::new();
    let path = with_snapshots(&dir, &[("gone.rs", "fn main() {}")]);
    let entities = dir.join("entities");
    fs::create_dir_all(&entities).unwrap();
    let on_disk = dir.entries();

    let error = run_on(entities.to_str().unwrap(), &path, false, engine).unwrap_err();
    let shown = shown_snapshot(&path, "gone.rs");
    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_UNREADABLE,
            &[shown]
        )
    );
    assert_eq!(dir.entries(), on_disk);
}
on_every_engine!(the_command_stops_on_a_bad_snapshot_and_writes_nothing);
