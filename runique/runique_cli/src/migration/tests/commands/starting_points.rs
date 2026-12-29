//! Each migration says where it starts from; two from the same point clash.
use std::fs;

use super::{
    super::*,
    plan_helpers::{built, columns_added, schema},
    test_engines::{TestEngine, run_on},
    waiting_replaced::{USERS, USERS_BIO, applied, everything, generated, project},
    written_batch::migrations_src,
};
use crate::{atomic::tests::TempDir, migration::utils::lib_file::*};

#[test]
fn a_migration_says_what_it_starts_from() {
    assert_eq!(
        started_from("// runique: from none\nfn up() {}"),
        Some("none")
    );
    assert_eq!(
        started_from("// tag\n  // runique: from m1_create_a_table \r\nfn up() {}"),
        Some("m1_create_a_table")
    );
    assert_eq!(started_from("fn up() {}\n"), None);
    assert_eq!(started_from("// see runique: from m1\n"), None);
}

// The line sits under the tag: `none` for a table no starting point is about,
// otherwise the last starting point of that very table and kind.
#[test]
fn a_planned_migration_starts_from_the_last_starting_point_of_its_table() {
    let (menus, plats, users) = (
        schema("menus", &[]),
        schema("plats", &[]),
        schema("eihwaz_users", &[]),
    );
    let starting_points: Vec<String> = [
        "m20250101_000000_create_plats_table",
        "m20250102_000000_alter_plats_table",
        "m20250103_000000_create_other_table",
        // A model's table of that name is not the extension of it.
        "m20250104_000000_create_eihwaz_users_table",
    ]
    .map(String::from)
    .to_vec();

    let diff = columns_added(&[&plats, &users]);
    let sorted = SortOrder {
        created: vec![CreateTable {
            table: menus.clone(),
        }],
        existing: vec!["plats".to_string()],
        extended: vec!["eihwaz_users".to_string()],
        ..SortOrder::default()
    };
    let plan = built(&diff, &sorted, "m", &starting_points);

    let from: Vec<Option<&str>> = plan.files.iter().map(|(_, c)| started_from(c)).collect();
    assert_eq!(
        from,
        [
            Some("none"),
            Some("m20250102_000000_alter_plats_table"),
            Some("none"),
        ]
    );
    for (path, content) in &plan.files {
        let second = content.lines().nth(1).unwrap();
        assert!(second.starts_with(FROM_MIGRATION), "{path}: {second}");
    }
}

/// A `migration/src` whose `lib.rs` declares `files` (module, started from).
pub(super) fn with_migrations(dir: &TempDir, files: &[(&str, Option<&str>)]) -> String {
    let mods: String = files.iter().map(|(m, _)| format!("mod {m};\n")).collect();
    let path = migrations_src(dir, Some(&mods));
    for (module, from) in files {
        let line = from.map_or(String::new(), |f| format!("{FROM_MIGRATION}{f}\n"));
        fs::write(format!("{path}/{module}.rs"), format!("{line}// body\n")).unwrap();
    }
    path
}

// Two migrations of a table from the same point: refused, naming the table
// and both. That includes two creations of the same table.
#[test]
fn two_migrations_of_a_table_from_the_same_point_are_refused() {
    let (create, a, b) = (
        "m20260101_000000_create_menus_table",
        "m20260102_000000_alter_menus_table",
        "m20260103_000000_alter_menus_table",
    );
    let dir = TempDir::new();
    let path = with_migrations(
        &dir,
        &[(create, Some("none")), (a, Some(create)), (b, Some(create))],
    );
    let error = check_parallel(&path).unwrap_err();
    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::PARALLEL_CHANGES,
            &[format!("menus: {a}, {b}")]
        )
    );
    assert_eq!(
        crate::utils::Refusal::about_of(&error),
        [crate::utils::About::Table("menus".to_string())]
    );

    let other = "m20260105_000000_create_menus_table";
    let dir = TempDir::new();
    let path = with_migrations(&dir, &[(create, Some("none")), (other, Some("none"))]);
    let error = check_parallel(&path).unwrap_err().to_string();
    assert!(error.contains(create) && error.contains(other), "{error}");
}

// A chain, two tables from `none`, a model's table and the extension of the
// same name, migrations that say nothing: all pass.
#[test]
fn migrations_that_follow_each_other_pass() {
    let dir = TempDir::new();
    let path = with_migrations(
        &dir,
        &[
            ("m20260101_000000_create_menus_table", Some("none")),
            ("m20260101_000000_create_plats_table", Some("none")),
            (
                "m20260102_000000_alter_menus_table",
                Some("m20260101_000000_create_menus_table"),
            ),
            (
                "m20260103_000000_alter_menus_table",
                Some("m20260102_000000_alter_menus_table"),
            ),
            ("m20260104_000000_create_eihwaz_users_table", Some("none")),
            ("m20260104_000000_extend_eihwaz_users_table", Some("none")),
            ("m20250101_000000_alter_menus_table", None),
            ("m20250102_000000_alter_menus_table", None),
            ("m0_by_hand", Some("none")),
            ("m0_by_hand_too", Some("none")),
        ],
    );

    check_parallel(&path).unwrap();
}

// A module of `lib.rs` whose file is missing: where it starts from is
// unknown, the check is refused, about that file.
#[test]
fn a_module_without_its_file_is_refused_by_the_parallel_check() {
    let dir = TempDir::new();
    let path = with_migrations(
        &dir,
        &[("m20260101_000000_create_menus_table", Some("none"))],
    );
    let missing = "m20260109_000000_alter_menus_table";
    fs::write(
        lib_path(&path),
        format!(
            "{}mod {missing};\n",
            fs::read_to_string(lib_path(&path)).unwrap()
        ),
    )
    .unwrap();
    let file = format!("{path}/{missing}.rs");

    let error = check_parallel(&path).unwrap_err();

    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
            &[file.as_str()]
        )
    );
    assert_eq!(
        crate::utils::Refusal::about_of(&error),
        [crate::utils::About::File(file)]
    );
}

// The whole command: an alteration starts from the applied creation, and
// keeps that line once it is applied.
fn the_command_chains_the_migrations_of_a_table(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let create = generated(&path).remove(0);
    assert_eq!(started_from(&create.1), Some("none"));
    applied(&entities, &path, engine);

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let files = generated(&path);
    let alter = files
        .iter()
        .find(|(name, _)| name.ends_with("_alter_users_table.rs"))
        .unwrap();
    assert_eq!(
        started_from(&alter.1),
        Some(create.0.trim_end_matches(".rs"))
    );
    // Applied: the tag goes, the line stays for the next check.
    applied(&entities, &path, engine);
    let alter = generated(&path)
        .into_iter()
        .find(|(name, _)| name.ends_with("_alter_users_table.rs"))
        .unwrap();
    assert!(!has_marker(&alter.1, WAIT_MIGRATION));
    assert_eq!(
        started_from(&alter.1),
        Some(create.0.trim_end_matches(".rs"))
    );
}
on_every_engine!(the_command_chains_the_migrations_of_a_table);

// The whole command on a project holding two parallel alterations: it stops
// before anything is computed, and writes nothing.
fn the_command_refuses_parallel_migrations_and_writes_nothing(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let create = generated(&path)
        .remove(0)
        .0
        .trim_end_matches(".rs")
        .to_string();
    for module in [
        "m20990101_000000_alter_users_table",
        "m20990102_000000_alter_users_table",
    ] {
        fs::write(
            format!("{path}/{module}.rs"),
            format!("{FROM_MIGRATION}{create}\n// body\n"),
        )
        .unwrap();
        let lib = fs::read_to_string(lib_path(&path)).unwrap();
        fs::write(lib_path(&path), format!("{lib}mod {module};\n")).unwrap();
    }
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    let before = everything(&dir);

    let error = run_on(&entities, &path, false, engine)
        .unwrap_err()
        .to_string();

    assert!(
        error.contains(
            "users: m20990101_000000_alter_users_table, m20990102_000000_alter_users_table"
        ),
        "{error}"
    );
    assert_eq!(everything(&dir), before);
}
on_every_engine!(the_command_refuses_parallel_migrations_and_writes_nothing);
