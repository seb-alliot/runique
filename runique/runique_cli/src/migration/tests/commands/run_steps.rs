//! The steps inside a run: markers, snapshots, `lib.rs`, order.
use std::{fs, path::Path};

use super::{
    super::*,
    plan_helpers::{built, schema, temp, without_any_model_the_framework_migrations_are_wired_in},
    removed_extend_block::extend_diff,
    test_engines::TestEngine,
};
use crate::{
    atomic::tests::TempDir,
    migration::{
        builder_data::read::{collect_data::snapshots::*, treat::adopt_lengths},
        types::ParsedFk,
        up::apply::prepare::{extend_snapshot_content, snapshot_upgrades},
        utils::lib_file::*,
    },
};

#[test]
fn an_extend_snapshot_is_marked_as_recording_lengths() {
    let content = extend_snapshot_content(&schema("eihwaz_users", &[]));
    assert!(content.starts_with(SNAPSHOT_LENGTHS_MARKER), "{content}");
    assert!(content.contains("create_table"), "{content}");
}

// A marker is a whole line, wherever it is; a line that only quotes it is not.
#[test]
fn a_marker_is_a_line_of_its_own_wherever_it_is() {
    let m = WAIT_MIGRATION;
    for content in [
        format!("{m}\nfn up() {{}}\n"),
        format!("fn up() {{}}\n{m}\n"),
        format!("fn up() {{}}\n{m}"),
        format!("fn up() {{}}\n \t{m}  \r\nfn down() {{}}\n"),
    ] {
        assert!(has_marker(&content, m), "{content:?}");
    }
    for content in [
        String::new(),
        "fn up() {}\n".to_string(),
        format!("{m}, as the doc says\n"),
        format!("// see {m}\n"),
        format!("{m}{m}\n"),
    ] {
        assert!(!has_marker(&content, m), "{content:?}");
        assert_eq!(without_marker(&content, m), content, "{content:?}");
    }
}

// Every line that is the marker goes, and only those: the other lines keep
// their own line endings.
#[test]
fn removing_a_marker_leaves_the_rest_byte_for_byte() {
    let m = WAIT_MIGRATION;
    let content = format!("a\r\n{m}\r\n  b\n// see {m}\n{m}\nc");
    assert_eq!(
        without_marker(&content, m),
        format!("a\r\n  b\n// see {m}\nc")
    );
    assert_eq!(without_marker(&content, SNAPSHOT_LENGTHS_MARKER), content);
}

// The lengths marker moved below a header still says the snapshot records
// lengths: its own are kept. Without the marker they are the model's.
#[test]
fn a_moved_lengths_marker_still_marks_the_snapshot() {
    let dir = TempDir::new();
    let recorded = generate_snapshot_file(&schema("menus", &[]));
    let mut longer = schema("menus", &[]);
    longer.columns[0].max_length = Some(80);
    let length_read_from = |content: String| {
        let path = dir.join("menus.rs");
        fs::write(&path, content).unwrap();
        let read = read_snapshot(path.to_str().unwrap()).unwrap();
        let mut previous = read.schema;
        if !read.records_lengths {
            adopt_lengths(&mut previous, &longer);
        }
        previous.columns[0].max_length
    };

    assert_eq!(length_read_from(recorded.clone()), Some(50));
    assert_eq!(
        length_read_from(format!("// header\n\n{recorded}")),
        Some(50)
    );
    assert_eq!(
        length_read_from(without_marker(&recorded, SNAPSHOT_LENGTHS_MARKER)),
        Some(80)
    );
}

/// Only an old-format snapshot with a model, that the batch doesn't
/// already write or take away, is written again: from its model, or from
/// its block for an extension.
#[test]
fn only_old_snapshots_the_batch_leaves_are_upgraded() {
    let m = "migration/src";
    let tables = [
        schema("old_untouched", &[]),
        schema("old_taken", &[]),
        schema("recorded", &[]),
    ];
    let blocks = [schema("eihwaz_users", &[])];
    let old_tables = [
        "old_untouched".to_string(),
        "old_taken".to_string(),
        "no_model".to_string(),
    ];
    let old_extensions = ["eihwaz_users".to_string()];
    let taken = [std::path::PathBuf::from(snapshot_file_path(m, "old_taken"))];

    let upgrades = snapshot_upgrades(m, &tables, &blocks, &old_tables, &old_extensions, &taken);
    let paths: Vec<String> = upgrades
        .iter()
        .map(|(path, _)| path.display().to_string())
        .collect();
    assert_eq!(
        paths,
        [
            snapshot_file_path(m, "old_untouched"),
            extend_snapshot_file_path(m, "eihwaz_users")
        ]
    );
    assert_eq!(upgrades[0].1, generate_snapshot_file(&tables[0]));
    assert!(upgrades[1].1.starts_with(SNAPSHOT_LENGTHS_MARKER));

    // The extension written by the batch too: nothing is left to upgrade
    // but the table.
    let taken = [
        taken[0].clone(),
        std::path::PathBuf::from(extend_snapshot_file_path(m, "eihwaz_users")),
    ];
    let upgrades = snapshot_upgrades(m, &tables, &blocks, &old_tables, &old_extensions, &taken);
    assert_eq!(upgrades.len(), 1);
    assert!(snapshot_upgrades(m, &tables, &blocks, &[], &[], &[]).is_empty());
}

/// The `vec![...]` of lib.rs is found by bracket depth and read entry by
/// entry, whatever the layout.
#[test]
fn lib_entries_are_read_whatever_the_layout() {
    let content = "fn m() -> Vec<X> { vec![Box::new(a::Migration), Box::new(b::Migration)] }";
    let (s, e) = find_vec_span(content).unwrap();
    assert_eq!(
        &content[s..e],
        "[Box::new(a::Migration), Box::new(b::Migration)]"
    );
    assert_eq!(
        extract_box_entries(&content[s..e]),
        ["Box::new(a::Migration)", "Box::new(b::Migration)"]
    );
    assert_eq!(find_vec_span("no list here"), None);
}
on_every_engine!(without_any_model_the_framework_migrations_are_wired_in);

#[test]
fn the_sea_orm_cli_placeholder_is_removed() {
    let dir = temp("placeholder");
    let m = dir.to_str().unwrap();
    let file = format!("{m}/{SEA_ORM_CLI_PLACEHOLDER_MODULE}.rs");
    fs::write(&file, "// placeholder").unwrap();
    fs::write(dir.join("keep.rs"), "// mine").unwrap();
    // It goes with the batch, even one that writes nothing else.
    commit_plan(&Plan::default(), m).unwrap();
    let (gone, kept) = (!Path::new(&file).exists(), dir.join("keep.rs").exists());
    let _ = fs::remove_dir_all(&dir);
    assert!(gone && kept);
}

/// A key to an existing table never holds a new table back.
#[test]
fn existing_targets_do_not_change_the_creation_order() {
    let zeta = schema("zeta", &["users"]);
    let alpha = schema("alpha", &["zeta"]);
    let sorted = creation_order(
        vec![CreateTable { table: alpha }, CreateTable { table: zeta }],
        |created| &created.table,
    );
    let names: Vec<&str> = sorted
        .iter()
        .map(|created| created.table.table_name.as_str())
        .collect();
    assert_eq!(names, ["zeta", "alpha"]);
}

#[test]
fn length_shrinks_at_their_boundaries() {
    assert!(length_may_shrink(Some(100), Some(50)));
    assert!(!length_may_shrink(Some(50), Some(50)), "same length");
    assert!(!length_may_shrink(Some(50), Some(100)));
    assert!(length_may_shrink(Some(300), None), "MySQL's VARCHAR(255)");
    assert!(!length_may_shrink(Some(255), None));
    assert!(!length_may_shrink(Some(100), None));
    assert!(length_may_shrink(None, Some(255)), "a first limit");
    assert!(length_may_shrink(None, Some(1000)));
    assert!(!length_may_shrink(None, None), "still no limit");
}

#[test]
fn decimal_shrinks_at_their_boundaries() {
    assert!(
        !decimal_may_shrink(Some((10, 2)), Some((10, 2))),
        "same precision"
    );
    assert!(
        !decimal_may_shrink(Some((10, 2)), Some((12, 4))),
        "both sides grow"
    );
    assert!(
        decimal_may_shrink(Some((10, 2)), Some((10, 1))),
        "fewer places"
    );
    assert!(
        decimal_may_shrink(Some((10, 2)), Some((10, 3))),
        "fewer integer digits"
    );
    assert!(decimal_may_shrink(None, Some((10, 2))), "first precision");
    assert!(!decimal_may_shrink(Some((10, 2)), None));
    assert!(!decimal_may_shrink(None, None), "still no precision");
}

/// 63 characters is the Postgres limit: 63 passes, 64 is refused.
#[test]
fn identifier_lengths_at_the_postgres_limit() {
    use crate::migration::builder_data::create::validate::name_too_long::long_names;
    let fk_to = |len: usize| ParsedFk {
        // "{table}_{from}_{to}_fkey" with table "t", from "c".
        to_table: "x".repeat(len - "t_c__fkey".len()),
        from_column: "c".into(),
        to_column: "id".into(),
        more_columns: Vec::new(),
        on_delete: crate::migration::FkAction::Cascade,
        on_update: crate::migration::FkAction::NoAction,
        name: None,
    };
    let index = |len: usize| crate::migration::types::ParsedIndex {
        name: "i".repeat(len),
        columns: vec!["title".into()],
        unique: false,
        ..ParsedIndex::default()
    };
    // A table that is created, with one key and one index of `len`
    // characters.
    let created = |len: usize| {
        CreateFound(vec![Create::Table(CreateTable {
            table: ParsedSchema {
                foreign_keys: vec![fk_to(len)],
                indexes: vec![index(len)],
                ..schema("t", &[])
            },
        })])
    };
    assert!(long_names(created(63).0.iter()).is_empty());
    assert!(created(63).treat().validate().is_ok());
    assert_eq!(long_names(created(64).0.iter()).len(), 2);
    assert!(created(64).treat().validate().is_err());
}

/// In a cycle of new tables, the key to a table created later waits for
/// it; a self key or a key to an earlier table doesn't.
#[test]
fn only_keys_to_later_new_tables_wait() {
    let schemas = [schema("a", &["b", "a"]), schema("b", &["a"])];
    let keys = cycle_keys(&[&schemas[0], &schemas[1]]);
    let forward: Vec<&str> = keys["a"]
        .forward
        .iter()
        .map(|f| f.to_table.as_str())
        .collect();
    assert_eq!(forward, ["b"], "self key and earlier table excluded");
    assert!(
        keys.get("b").is_none_or(|k| k.forward.is_empty()),
        "a is created before b"
    );
    assert_eq!(keys["b"].closing.len(), 1);
}

#[test]
fn extend_blocks_are_planned_until_their_snapshot_matches() {
    let (entities, migrations) = (temp("ext_ent"), temp("ext_mig"));
    let (e, m) = (entities.to_str().unwrap(), migrations.to_str().unwrap());
    fs::write(
        entities.join("ext.rs"),
        r#"extend! { table: "eihwaz_users", fields: { bio: text } }"#,
    )
    .unwrap();
    let (tables, diff) = extend_diff(e, m);
    assert_eq!(tables, ["eihwaz_users"]);
    assert_eq!(diff.create.columns()[0].column.name, "bio");
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );
}

#[test]
fn an_extend_change_enters_the_plan_with_its_module_and_no_snapshot() {
    let (entities, migrations) = (temp("ext_plan_ent"), temp("ext_plan_mig"));
    let (e, m) = (entities.to_str().unwrap(), migrations.to_str().unwrap());
    fs::write(
        entities.join("ext.rs"),
        r#"extend! { table: "eihwaz_users", fields: { bio: text } }"#,
    )
    .unwrap();
    let (tables, diff) = extend_diff(e, m);
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );

    let sorted = SortOrder {
        extended: tables.clone(),
        ..SortOrder::default()
    };
    let plan = built(&diff, &sorted, m, &[]);

    let paths: Vec<&str> = plan.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [seaorm_extend_file_path(
            m,
            "20260101_000000",
            "eihwaz_users"
        )]
    );
    assert!(plan.files[0].1.contains("bio"), "{}", plan.files[0].1);
    assert!(
        plan.files[0]
            .1
            .contains(r#".table(Alias::new("eihwaz_users"))"#),
        "{}",
        plan.files[0].1
    );
    assert_eq!(
        plan.lib_modules,
        ["m20260101_000000_extend_eihwaz_users_table"]
    );

    // Nothing extended: no file.
    let empty = built(&diff, &SortOrder::default(), m, &[]);
    assert!(empty.files.is_empty() && empty.lib_modules.is_empty());
}
