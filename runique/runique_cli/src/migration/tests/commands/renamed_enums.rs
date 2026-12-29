//! An enum renamed, through the whole command.
use std::fs;

use super::{
    super::*,
    enum_migrations::{
        BOOKS, NOVEL_DECLARED, books_applied, migration, migration_names, renaming_values,
    },
    test_engines::{TestEngine, run_on},
    waiting_replaced::applied,
};
use crate::{atomic::tests::TempDir, migration::builder_data::read::collect_data::snapshots::*};

/// `BOOKS` with its enum under the name `Category`.
pub(super) fn books_as_category() -> String {
    BOOKS.replace("Genre", "Category")
}

/// The enum the snapshot of `table` names for `column`.
pub(super) fn enum_in_snapshot(path: &str, table: &str, column: &str) -> Option<String> {
    parse_create_file(&snapshot_file_path(path, table))
        .unwrap()
        .columns
        .into_iter()
        .find(|found| found.name == column)
        .and_then(|found| found.enum_name)
}

/// The names of the enums that have a snapshot.
pub(super) fn enums_recorded(path: &str) -> Vec<String> {
    read_enum_snapshots(path)
        .unwrap()
        .into_iter()
        .map(|recorded| recorded.name)
        .collect()
}

// The enum of two columns takes another name in the model: one migration,
// the enum's, before any table, that renames it. Nothing is created, and no
// table has a migration of its own. Where the column is text (MySQL, SQLite)
// the rename has nothing to run, and is still what makes the snapshots follow.
fn a_renamed_enum_is_one_migration_that_renames_it(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(format!("{entities}/book.rs"), books_as_category()).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(migration_names(&path)[3..], ["rename_category_enum"]);
    let of_enum = migration(&path, "rename_category_enum");
    let up = of_enum.split("async fn down").next().unwrap();
    match engine.engine {
        DatabaseEngine::PostgreSQL => assert!(
            up.contains(r#"runtime::rename_enum_type(manager, "genre", "category").await?;"#),
            "{of_enum}"
        ),
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => {
            assert!(
                of_enum.contains("Nothing to run on this engine"),
                "{of_enum}"
            );
            assert!(!of_enum.contains("rename_enum_type"), "{of_enum}");
        }
    }
    assert!(!of_enum.contains("create_enum_type"), "{of_enum}");
    // Waiting: the snapshots still tell what the database has.
    assert_eq!(enums_recorded(&path), ["genre"]);
}
on_every_engine!(a_renamed_enum_is_one_migration_that_renames_it);

// Applied: the enum is recorded under its new name and no longer under the
// former one, the snapshots of its tables name it as it is, and the command
// has nothing left to write.
fn an_applied_rename_is_followed_by_every_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    let books_before = fs::read_to_string(snapshot_file_path(&path, "books")).unwrap();
    fs::write(format!("{entities}/book.rs"), books_as_category()).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    applied(&entities, &path, engine);

    assert_eq!(enums_recorded(&path), ["category"]);
    assert_eq!(
        enum_in_snapshot(&path, "books", "genre").as_deref(),
        Some("Category")
    );
    assert_eq!(
        enum_in_snapshot(&path, "books_genres", "value").as_deref(),
        Some("Category")
    );
    // Nothing but the name of the enum changed in the table's snapshot.
    assert_eq!(
        fs::read_to_string(snapshot_file_path(&path, "books")).unwrap(),
        books_before.replace("\"Genre\"", "\"Category\"")
    );

    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(an_applied_rename_is_followed_by_every_snapshot);

// Renamed, and a value renamed too: the enum takes its name before the
// tables, its value after them, under the new name of the enum.
fn a_renamed_enum_with_a_renamed_value_is_two_migrations(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        books_as_category().replace("[Roman, Policier]", NOVEL_DECLARED),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path)[3..],
        ["rename_category_enum", &renaming_values(engine, "category")]
    );
    let values = migration(&path, &renaming_values(engine, "category"));
    // The second starts from the first: two migrations of one enum that
    // started from the same point would be taken for a parallel change.
    let renaming = lib_modules(&path).unwrap()[3].clone();
    assert_eq!(started_from(&values), Some(renaming.as_str()));
    assert_ne!(
        started_from(&migration(&path, "rename_category_enum")),
        started_from(&values)
    );
    assert!(
        values.contains(
            r#"runtime::rename_enum_value(manager, "category", "Roman", "Novel", &[("books", "genre"), ("books_genres", "value")]).await?;"#
        ),
        "{values}"
    );

    applied(&entities, &path, engine);
    assert_eq!(enums_recorded(&path), ["category"]);
    assert_eq!(
        read_enum_snapshots(&path).unwrap()[0].values,
        ["Novel", "Policier"]
    );
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        5,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(a_renamed_enum_with_a_renamed_value_is_two_migrations);

// A value renamed with nothing else: the snapshots of the tables take the
// new value too, though no table has a migration of its own.
fn the_snapshots_of_the_tables_follow_the_values_of_their_enum(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", NOVEL_DECLARED),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);

    for (table, column) in [("books", "genre"), ("books_genres", "value")] {
        let values = parse_create_file(&snapshot_file_path(&path, table))
            .unwrap()
            .columns
            .into_iter()
            .find(|found| found.name == column)
            .unwrap()
            .enum_string_values;
        assert_eq!(values, ["Novel", "Policier"], "{table}.{column}");
    }
}
on_every_engine!(the_snapshots_of_the_tables_follow_the_values_of_their_enum);
