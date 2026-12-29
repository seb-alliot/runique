//! The tag of a migration nothing applied yet.
use super::{
    super::*,
    plan_helpers::{built, columns_added, schema},
};

// Created, altered or extended: the migration starts with the tag, on a line
// of its own. The plan holds no snapshot: `migration up` writes it.
#[test]
fn every_generated_migration_starts_with_the_waiting_tag() {
    let (menus, plats, users) = (
        schema("menus", &[]),
        schema("plats", &[]),
        schema("eihwaz_users", &[]),
    );
    let tag = format!("{WAIT_MIGRATION}\n");

    let diff = columns_added(&[&plats, &users]);
    let sorted = SortOrder {
        created: vec![CreateTable {
            table: menus.clone(),
        }],
        existing: vec!["plats".to_string()],
        extended: vec!["eihwaz_users".to_string()],
        ..SortOrder::default()
    };
    let plan = built(&diff, &sorted, "m", &[]);

    assert_eq!(
        plan.lib_modules,
        [
            "m20260101_000000_create_menus_table",
            "m20260101_000000_alter_plats_table",
            "m20260101_000000_extend_eihwaz_users_table",
        ]
    );
    assert_eq!(plan.files.len(), 3);
    for (path, migration) in &plan.files {
        assert!(!path.contains("/snapshots/"), "{path}");
        assert!(migration.starts_with(&tag), "{path}: {migration}");
        assert_eq!(migration.matches(WAIT_MIGRATION).count(), 1, "{path}");
    }
}

// The tag is a comment: a tagged migration is read back as before.
#[test]
fn a_tagged_migration_is_still_read_back() {
    let menus = schema("menus", &[]);
    let sorted = SortOrder {
        created: vec![CreateTable {
            table: menus.clone(),
        }],
        ..SortOrder::default()
    };
    let plan = built(&Diff::default(), &sorted, "m", &[]);

    let read = parse_seaorm_source(&plan.files[0].1).unwrap();
    assert_eq!(read.table_name, "menus");
    assert!(read.columns.iter().any(|c| c.name == "title"));
}
