//! The stages of a run.
use super::{super::*, plan_helpers::written_from};

const STAGES: [(Stage, &str); 6] = [
    (Stage::CreateEnums, "create_enums"),
    (Stage::RenameEnums, "rename_enums"),
    (Stage::AddEnumValues, "add_enum_values"),
    (Stage::Tables, "tables"),
    (Stage::EnumValues, "enum_values"),
    (Stage::DropTables, "drop_tables"),
];

/// The plan of a run whose files are `files`, each of a stage and named,
/// put in the order of the run and written under `m`.
fn planned(files: &[(Stage, &str)], starting_points: &[String]) -> Plan {
    written_from(
        crate::migration::orchestrator::run_order(FileChanges::listed(files)),
        "m",
        starting_points,
    )
}

// The plan comes out in the order of the run, each file beside its module,
// whatever the order the stages were given in.
#[test]
fn the_stages_of_a_run_come_out_in_their_order() {
    let given: Vec<(Stage, &str)> = STAGES.iter().rev().copied().collect();

    let plan = planned(&given, &[]);

    let order = STAGES.map(|(_, name)| name);
    assert_eq!(plan.lib_modules, order);
    let paths: Vec<&str> = plan.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(paths, order.map(|name| format!("m/{name}.rs")));
}

// Each stage has a place of its own: two that shared one would be mixed.
#[test]
fn every_stage_has_its_own_place() {
    let places: std::collections::BTreeSet<Order> =
        STAGES.iter().map(|(stage, _)| Order::of(*stage)).collect();

    assert_eq!(places.len(), STAGES.len());
}

// A stage given several files keeps them as they were given.
#[test]
fn the_files_of_a_stage_keep_the_order_they_were_given_in() {
    let given = ["shop", "book", "author"].map(|name| (Stage::Tables, name));

    assert_eq!(planned(&given, &[]).lib_modules, ["shop", "book", "author"]);
}

// A file starts from the last migration about the same thing, and one the
// run puts before it counts like a starting point: an enum renamed then given a
// value has two migrations, the second starting from the first.
#[test]
fn a_file_starts_from_what_the_run_puts_before_it() {
    let starting_points = [
        "m20250101_000000_create_genre_enum".to_string(),
        "m20250101_000000_create_books_table".to_string(),
    ];

    let plan = planned(
        &[
            (Stage::EnumValues, "m20260101_000000_alter_genre_enum"),
            (Stage::RenameEnums, "m20260101_000000_rename_genre_enum"),
            (Stage::Tables, "m20260101_000000_alter_books_table"),
        ],
        &starting_points,
    );

    assert_eq!(
        plan.lib_modules,
        [
            "m20260101_000000_rename_genre_enum",
            "m20260101_000000_alter_books_table",
            "m20260101_000000_alter_genre_enum",
        ]
    );
    let from: Vec<Option<&str>> = plan.files.iter().map(|(_, c)| started_from(c)).collect();
    assert_eq!(
        from,
        [
            Some("m20250101_000000_create_genre_enum"),
            Some("m20250101_000000_create_books_table"),
            Some("m20260101_000000_rename_genre_enum"),
        ]
    );
}
