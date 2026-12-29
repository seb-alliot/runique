//! An `extend!{}` block removed since its columns were applied.
use std::fs;

use super::{
    super::*,
    test_engines::{TestEngine, run_on},
    waiting_replaced::{generated, project},
    written_batch::migrations_src,
};
use crate::{
    atomic::tests::TempDir,
    migration::{
        builder_data::read::{
            apply::compared::compared_extensions, collect_data::snapshots::*,
            treat::adopt_extension_lengths,
        },
        tests::{created_of, deleted_of, updated_of},
        up::apply::prepare::extend_snapshot_content,
    },
};

pub(super) const PROFILE: &str =
    r#"extend! { table: "eihwaz_users", fields: { bio: text, website: url } }"#;
pub(super) const PROFILE_BIO: &str = r#"extend! { table: "eihwaz_users", fields: { bio: text } }"#;
pub(super) const PROFILE_EMPTY: &str = r#"extend! { table: "eihwaz_users", fields: { } }"#;
pub(super) const TEAM: &str = r#"extend! { table: "eihwaz_groups", fields: { motto: text } }"#;

/// A project whose `blocks` (file name, content) are applied: their
/// snapshots are there, as `migration up` writes them, and nothing waits.
/// Written directly: a second migration of the same table in the same second
/// would take the name of the first.
pub(super) fn extended_project(
    dir: &TempDir,
    blocks: &[(&str, &str)],
    engine: &TestEngine,
) -> (String, String) {
    let (entities, path) = project(dir);
    for (name, content) in blocks {
        fs::write(format!("{entities}/{name}"), content).unwrap();
    }
    fs::create_dir_all(extend_snapshot_dir(&path)).unwrap();
    for schema in merge_extend_schemas(scan_extend_blocks(&entities).unwrap()) {
        fs::write(
            extend_snapshot_file_path(&path, &schema.table_name),
            extend_snapshot_content(&schema),
        )
        .unwrap();
    }
    run_on(&entities, &path, false, engine).unwrap();
    assert!(generated(&path).is_empty(), "nothing to migrate");
    (entities, path)
}

/// The extended framework tables that change, and what the variants answer
/// about the `extend!{}` blocks of `entities`, from what the read hands
/// them: the blocks merged, their snapshots as read.
pub(super) fn extend_diff(entities: &str, path: &str) -> (Vec<String>, Diff) {
    let blocks = merge_extend_schemas(scan_extend_blocks(entities).unwrap());
    let mut unreadable = Vec::new();
    let snapshots = adopt_extension_lengths(read_extend_snapshots(path, &mut unreadable), &blocks);
    assert!(unreadable.is_empty(), "{unreadable:?}");
    let state = ReadState {
        extensions: blocks,
        extension_snapshots: snapshots,
        ..ReadState::default()
    };
    let renamed = RenameFound::collect(&state);
    let diff = Diff {
        create: created_of(CreateFound::collect(&state, &renamed, EnumStorage::Text).0),
        update: updated_of(UpdateFound::collect(&state, &renamed, EnumStorage::Text).couples),
        delete: deleted_of(DeleteFound::collect(&state, &renamed, EnumStorage::Text).0),
        rename: RenameAnswer(renamed.treat().0),
        ..Diff::default()
    };
    let tables = compared_extensions(&state)
        .into_iter()
        .map(|(_, block)| block.table_name)
        .filter(|table| diff.touches(table))
        .collect();
    (tables, diff)
}

/// The names of the columns a run would drop, per table.
pub(super) fn dropped_by_extensions(entities: &str, path: &str) -> Vec<(String, Vec<String>)> {
    let (tables, diff) = extend_diff(entities, path);
    tables
        .into_iter()
        .map(|table| {
            let mut columns: Vec<String> = diff
                .delete
                .columns()
                .into_iter()
                .filter(|deleted| deleted.table == table)
                .map(|deleted| deleted.column.name)
                .collect();
            columns.sort();
            assert!(
                !diff
                    .create
                    .columns()
                    .iter()
                    .any(|created| created.table == table),
                "{table}"
            );
            (table, columns)
        })
        .collect()
}

// The tables of `snapshots/runique/`: the `.rs` files, by their name, sorted.
// No folder, no table.
#[test]
fn the_extended_tables_are_the_snapshots_of_their_folder() {
    let dir = TempDir::new();
    let path = migrations_src(&dir, None);
    assert!(extended_tables(&path).is_empty(), "no folder yet");

    let folder = extend_snapshot_dir(&path);
    fs::create_dir_all(format!("{folder}/a_folder")).unwrap();
    for name in ["eihwaz_users.rs", "eihwaz_groups.rs", "notes.txt", "bare"] {
        fs::write(format!("{folder}/{name}"), "").unwrap();
    }
    // A snapshot of a model, in the folder beside, is not an extension.
    fs::create_dir_all(snapshot_dir(&path)).unwrap();
    fs::write(snapshot_file_path(&path, "posts"), "").unwrap();

    assert_eq!(extended_tables(&path), ["eihwaz_groups", "eihwaz_users"]);
}
