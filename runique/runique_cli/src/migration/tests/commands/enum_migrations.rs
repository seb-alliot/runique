//! An enum through the whole command: its own migrations, its snapshot.
use std::{fs, path::Path};

use super::{
    super::*,
    test_engines::{TestEngine, run_on},
    waiting_replaced::{USERS, applied, project},
};
use crate::{atomic::tests::TempDir, migration::builder_data::read::collect_data::snapshots::*};

/// `Roman` became `Novel`, and the model says so: the rename is declared, not
/// guessed from the place.
pub(super) const NOVEL_DECLARED: &str = r#"[Novel [changed_from: "Roman"], Policier]"#;

pub(super) const BOOKS: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier] },
    { title: text [required], genre: choice [enum(Genre), required], genres: checkbox [enum(Genre)] } }"#;

/// The migrations of `lib.rs` in the order they run, each without its date:
/// `create_books_table`, `alter_genre_enum`.
pub(super) fn migration_names(path: &str) -> Vec<String> {
    lib_modules(path)
        .unwrap()
        .iter()
        .filter_map(|module| module.strip_prefix('m')?.splitn(3, '_').nth(2))
        .map(str::to_string)
        .collect()
}

/// The content of the migration of `lib.rs` whose name ends on `ending`.
pub(super) fn migration(path: &str, ending: &str) -> String {
    let module = lib_modules(path)
        .unwrap()
        .into_iter()
        .find(|module| module.ends_with(ending))
        .unwrap_or_else(|| panic!("no migration ends on {ending}"));
    fs::read_to_string(format!("{path}/{module}.rs")).unwrap()
}

/// The migration that renames values of the enum `name`: the one that
/// extends it, before the tables, where it is an object of the database; the
/// one that rewrites the rows, after them, where it is text.
pub(super) fn renaming_values(engine: &TestEngine, name: &str) -> String {
    match engine.engine {
        DatabaseEngine::PostgreSQL => format!("extend_{name}_enum"),
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => format!("alter_{name}_enum"),
    }
}

/// The values the snapshot of the enum `genre` holds, when there is one.
pub(super) fn genre_recorded(path: &str) -> Option<Vec<String>> {
    read_enum_snapshots(path)
        .unwrap()
        .into_iter()
        .find(|recorded| recorded.name == "genre")
        .map(|recorded| recorded.values)
}

/// A project whose `books` model is migrated and applied on `engine`.
pub(super) fn books_applied(dir: &TempDir, engine: &TestEngine) -> (String, String) {
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/book.rs"), BOOKS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    (entities, path)
}

// A new enum has its own migration, before the tables that use it: it
// creates the type, which the files of the tables don't.
fn a_new_enum_is_created_by_its_own_migration_before_its_tables(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/book.rs"), BOOKS).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path),
        [
            "create_genre_enum",
            "create_books_table",
            "create_books_genres_table"
        ]
    );
    let of_enum = migration(&path, "create_genre_enum");
    assert!(has_marker(&of_enum, WAIT_MIGRATION));
    let created = r#"runtime::create_enum_type(manager, "genre", &["Roman", "Policier"]).await?;"#;
    assert!(of_enum.contains(created), "{of_enum}");
    for table in ["create_books_table", "create_books_genres_table"] {
        let of_table = migration(&path, table);
        assert!(!of_table.contains("create_enum_type"), "{of_table}");
        assert!(!of_table.contains("Type::create()"), "{of_table}");
    }
    // Not applied yet: the enum has no snapshot.
    assert_eq!(genre_recorded(&path), None);
}
on_every_engine!(a_new_enum_is_created_by_its_own_migration_before_its_tables);

// Applied, the enum is recorded; run again, the command has nothing to write.
fn an_applied_enum_is_recorded_and_not_migrated_again(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);

    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );
    assert!(!has_marker(
        &migration(&path, "create_genre_enum"),
        WAIT_MIGRATION
    ));

    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        3,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(an_applied_enum_is_recorded_and_not_migrated_again);

// A value renamed in an enum two columns use: one migration, the enum's,
// with one rename that names both columns. No table has a
// migration of its own.
fn a_renamed_value_is_one_migration_of_the_enum_with_every_place(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", NOVEL_DECLARED),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path),
        [
            "create_genre_enum",
            "create_books_table",
            "create_books_genres_table",
            &renaming_values(engine, "genre")
        ]
    );
    let of_enum = migration(&path, &renaming_values(engine, "genre"));
    let up = of_enum.split("async fn down").next().unwrap();
    assert_eq!(up.matches("rename_enum_value").count(), 1, "{of_enum}");
    assert!(
        up.contains(
            r#"runtime::rename_enum_value(manager, "genre", "Roman", "Novel", &[("books", "genre"), ("books_genres", "value")]).await?;"#
        ),
        "{of_enum}"
    );
    // Waiting: the snapshot still holds what the database has.
    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );

    applied(&entities, &path, engine);
    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Novel".to_string(), "Policier".to_string()])
    );
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(a_renamed_value_is_one_migration_of_the_enum_with_every_place);

// The value is the default of its column and is in the condition of an index:
// once applied, the snapshot holds it under its new name, and the command has
// nothing left to write. Under MySQL, no index has a condition.
fn a_renamed_value_is_followed_by_the_defaults_and_the_conditions(engine: &TestEngine) {
    let condition = match engine.engine {
        DatabaseEngine::MySQL => "",
        _ => r#", meta: { indexes: [(title) where (genre eq "Roman") as "books_kept"] }"#,
    };
    let model = |values: &str, value: &str| {
        format!(
            r#"model! {{ Book, table: "books", pk: id => i32, enums: {{ Genre: {values} }},
    {{ title: text [required], genre: choice [enum(Genre), default: "Roman"] }}{condition} }}"#
        )
        .replace(r#"default: "Roman""#, &format!("default: {value:?}"))
        .replace(r#"eq "Roman""#, &format!("eq {value:?}"))
    };
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(
        format!("{entities}/book.rs"),
        model("[Roman, Policier]", "Roman"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);

    fs::write(
        format!("{entities}/book.rs"),
        model(NOVEL_DECLARED, "Novel"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);

    let snapshot = fs::read_to_string(snapshot_file_path(&path, "books")).unwrap();
    assert!(!snapshot.contains("Roman"), "{snapshot}");
    let written = migration_names(&path);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(migration_names(&path), written);
}
on_every_engine!(a_renamed_value_is_followed_by_the_defaults_and_the_conditions);

// The enum is recorded by its migration on every engine, where its column is
// text too (MySQL, SQLite): without it the snapshot would keep the former
// values, and the next rename would be taken for an addition.
fn an_enum_is_recorded_by_its_migration(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);

    let created = migration(&path, "create_genre_enum");
    assert!(created.contains("create_enum_type"), "{created}");
    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );

    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", "[Roman, Policier, Essai]"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let added = migration(&path, "extend_genre_enum");
    assert!(added.contains("add_enum_value"), "{added}");

    applied(&entities, &path, engine);
    assert_eq!(
        genre_recorded(&path).unwrap(),
        ["Roman", "Policier", "Essai"]
    );
    // Recorded: nothing left to migrate.
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(an_enum_is_recorded_by_its_migration);

// A project migrated before enums had snapshots: its enums are known from the
// snapshots of its tables. They are not created again, and the next
// `migration up` gives each its snapshot with the values the database has,
// with no migration.
fn a_project_without_enum_snapshots_gets_them_with_no_migration(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::remove_dir_all(enum_snapshot_dir(&path)).unwrap();

    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        3,
        "{:?}",
        migration_names(&path)
    );
    assert_eq!(genre_recorded(&path), None, "makemigrations writes none");

    applied(&entities, &path, engine);
    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );
}
on_every_engine!(a_project_without_enum_snapshots_gets_them_with_no_migration);

// The same project, with a value renamed since: the snapshot written holds
// the former value, the one the database has, and the rename is migrated.
fn a_project_without_enum_snapshots_still_has_its_rename_found(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::remove_dir_all(enum_snapshot_dir(&path)).unwrap();
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", NOVEL_DECLARED),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        *migration_names(&path).last().unwrap(),
        renaming_values(engine, "genre")
    );
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
    let of_enum = migration(&path, &renaming_values(engine, "genre"));
    assert!(
        of_enum.contains(r#"rename_enum_value(manager, "genre", "Roman", "Novel","#),
        "{of_enum}"
    );
    assert!(!of_enum.contains("create_enum_type"), "{of_enum}");
    // `makemigrations` writes no snapshot: `migration up` writes the one of
    // the enum, as the rename leaves it.
    assert_eq!(genre_recorded(&path), None);
    applied(&entities, &path, engine);
    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Novel".to_string(), "Policier".to_string()])
    );
}
on_every_engine!(a_project_without_enum_snapshots_still_has_its_rename_found);

// An enum that is new and one that is given a value, in one run: both before
// the tables.
fn a_created_enum_and_an_added_value_run_before_the_tables(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", "[Roman, Policier, Essai]"),
    )
    .unwrap();
    fs::write(
        format!("{entities}/shop.rs"),
        r#"model! { Shop, table: "shops", pk: id => i32, enums: { Size: [Small, Large] },
            { name: text [required], size: choice [enum(Size), required] } }"#,
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path)[3..],
        [
            "create_size_enum",
            "extend_genre_enum",
            "create_shops_table"
        ]
    );
    let of_enum = migration(&path, "extend_genre_enum");
    assert!(
        of_enum.contains(r#"runtime::add_enum_value(manager, "genre", "Essai").await?;"#),
        "{of_enum}"
    );
}
on_every_engine!(a_created_enum_and_an_added_value_run_before_the_tables);

// A value added and made the default of its column, beside one renamed: the
// enum has the value before the table's default names it. Where the enum is
// text, the rename rewrites the rows after the table's migration: two
// migrations of one enum, the second starting from the first.
fn an_added_value_comes_before_the_table_that_takes_it_as_default(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS
            .replace(
                "[Roman, Policier]",
                r#"[Novel [changed_from: "Roman"], Policier, Essai]"#,
            )
            .replace(
                "genre: choice [enum(Genre), required]",
                r#"genre: choice [enum(Genre), required, default: "Essai"]"#,
            ),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    let files: &[&str] = match engine.engine {
        DatabaseEngine::PostgreSQL => &["extend_genre_enum", "alter_books_table"],
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => {
            &["extend_genre_enum", "alter_books_table", "alter_genre_enum"]
        }
    };
    assert_eq!(migration_names(&path)[3..], *files);
    let values = migration(&path, files[files.len() - 1]);
    if files.len() == 3 {
        let added = lib_modules(&path).unwrap()[3].clone();
        assert_eq!(started_from(&values), Some(added.as_str()));
        assert!(!values.contains("add_enum_value"), "{values}");
    }
    let of_table = migration(&path, "alter_books_table");
    assert!(of_table.contains(r#".default("Essai")"#), "{of_table}");

    applied(&entities, &path, engine);
    assert_eq!(
        genre_recorded(&path).unwrap(),
        ["Novel", "Policier", "Essai"]
    );
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(migration_names(&path).len(), 3 + files.len());
}
on_every_engine!(an_added_value_comes_before_the_table_that_takes_it_as_default);

// The enum goes with the last table that used it: once the drop is applied,
// its snapshot is taken away, and the same enum declared again is a new one.
fn an_enum_no_table_uses_any_more_loses_its_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::remove_file(format!("{entities}/book.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();
    // Waiting: the tables are still there, and so is the enum.
    assert!(genre_recorded(&path).is_some());

    applied(&entities, &path, engine);
    assert_eq!(genre_recorded(&path), None);
    assert!(!Path::new(&enum_snapshot_file_path(&path, "genre")).exists());
}
on_every_engine!(an_enum_no_table_uses_any_more_loses_its_snapshot);

// The other side: an enum still used by a table keeps its snapshot when
// another table is dropped.
fn an_enum_still_used_keeps_its_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::remove_file(format!("{entities}/user.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();
    applied(&entities, &path, engine);

    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );
}
on_every_engine!(an_enum_still_used_keeps_its_snapshot);
