//! `lib.rs` and the head of a file.
use super::{
    super::*,
    dropped_table::CHILD_WITH_ENUM,
    enum_stages::FRESH,
    key_actions::OWNER,
    statement_steps::{applied_models, write_and_run},
};

// `lib.rs` names the framework's migrations first, in their order, then every
// file of the run in the order it runs, each declared once as a module and
// once in `migrations()`. A file says which migration of its table it follows.
fn lib_names_the_framework_first_and_each_file_once_in_run_order(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(
        &dir,
        &[("owner", OWNER), ("child", CHILD_WITH_ENUM)],
        engine,
    );
    write_and_run(
        &entities,
        &path,
        &[
            (
                "owner",
                &OWNER.replace(
                    "name: text [required],",
                    "name: text [required], city: text [nullable],",
                ),
            ),
            ("fresh", FRESH),
        ],
        false,
        engine,
    );

    let lib = fs::read_to_string(lib_path(&path)).unwrap();
    let modules = lib_modules(&path).unwrap();
    assert_eq!(modules.len(), 6, "{modules:?}");
    let registered: Vec<&str> = lib
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Box::new("))
        .collect();
    let framework = [
        "migrations_table::EihwazUsersMigration)",
        "migrations_table::EihwazSessionsMigration)",
        "migrations_table::AdminTableMigration)",
        "migrations_table::EihwazHistoryMigration)",
        "migrations_table::EihwazResetTokensMigration)",
        "migrations_table::EihwazIndexesMigration)",
        "runique_cli::table_runique::eihwaz_migration::EihwazMigrationMigration)",
    ];
    let modules_registered: Vec<String> = modules
        .iter()
        .map(|module| format!("{module}::Migration),"))
        .collect();
    let expected: Vec<&str> = framework
        .iter()
        .copied()
        .chain(modules_registered.iter().map(String::as_str))
        .map(|call| call.trim_end_matches(','))
        .collect();
    assert_eq!(
        registered
            .iter()
            .map(|call| call.trim_end_matches(','))
            .collect::<Vec<_>>(),
        expected,
        "{lib}"
    );
    for module in &modules {
        assert_eq!(lib.matches(&format!("mod {module};")).count(), 1, "{lib}");
        assert!(path_exists(&path, module), "{module}");
    }
    assert_eq!(lib.matches("\nmod ").count(), modules.len(), "{lib}");

    let create_owner = modules
        .iter()
        .find(|m| m.ends_with("create_owner_table"))
        .unwrap();
    let altered = migration(&path, "alter_owner_table");
    assert_eq!(
        altered.lines().take(2).collect::<Vec<_>>(),
        [
            WAIT_MIGRATION.to_string(),
            format!("{FROM_MIGRATION}{create_owner}")
        ]
    );
    let created = migration(&path, "create_fresh_table");
    assert_eq!(
        created.lines().take(2).collect::<Vec<_>>(),
        [WAIT_MIGRATION, "// runique: from none"]
    );
    assert!(!altered.contains(RENAMED_TABLE) && !created.contains(RENAMED_TABLE));
}
on_every_engine!(lib_names_the_framework_first_and_each_file_once_in_run_order);

fn path_exists(path: &str, module: &str) -> bool {
    Path::new(&format!("{path}/{module}.rs")).is_file()
}
