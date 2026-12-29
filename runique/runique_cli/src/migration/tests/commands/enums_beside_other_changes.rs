//! An enum beside what else changes in the same run.
use std::fs;

use super::{
    super::*,
    enum_migrations::{
        BOOKS, NOVEL_DECLARED, books_applied, migration, migration_names, renaming_values,
    },
    renamed_enums::{books_as_category, enum_in_snapshot, enums_recorded},
    test_engines::{TestEngine, run_on},
    waiting_replaced::{applied, project},
};
use crate::{atomic::tests::TempDir, migration::builder_data::read::collect_data::snapshots::*};

// Two enums created by the same run: applied, each has its snapshot.
fn two_enums_applied_together_are_both_recorded(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    let books = r#"model! { Book, table: "books", pk: id => i32,
    enums: { Genre: [Roman, Policier], Size: [Small, Large] },
    { title: text [required], genre: choice [enum(Genre), required], size: choice [enum(Size), required] } }"#;
    fs::write(format!("{entities}/book.rs"), books).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    applied(&entities, &path, engine);

    let mut recorded = enums_recorded(&path);
    recorded.sort();
    assert_eq!(recorded, ["genre", "size"]);
}
on_every_engine!(two_enums_applied_together_are_both_recorded);

// An enum renamed while its table gets a column: the table has a migration
// of its own, so its snapshot is written from the model, new column
// included, and not from the former snapshot with the enum corrected.
fn a_table_changed_with_its_renamed_enum_keeps_its_own_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    let books = books_as_category().replace(
        "title: text [required],",
        "title: text [required], pages: int [nullable],",
    );
    assert_ne!(books, books_as_category());
    fs::write(format!("{entities}/book.rs"), books).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    applied(&entities, &path, engine);

    let columns = parse_create_file(&snapshot_file_path(&path, "books"))
        .unwrap()
        .columns;
    assert!(columns.iter().any(|column| column.name == "pages"));
    assert_eq!(
        enum_in_snapshot(&path, "books", "genre").as_deref(),
        Some("Category")
    );
}
on_every_engine!(a_table_changed_with_its_renamed_enum_keeps_its_own_snapshot);

pub(super) const NOVEL: (&str, &str) = ("[Roman, Policier]", NOVEL_DECLARED);

// A value renamed, and its column renamed too: the enum's migration runs
// after the table's, and names the column as it is by then.
fn a_value_renamed_with_its_column_names_the_column_as_it_is_by_then(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS
            .replace(
                "genre: choice [enum(Genre), required]",
                r#"style: choice [enum(Genre), required, changed_from: "genre"]"#,
            )
            .replace(NOVEL.0, NOVEL.1),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    let order = match engine.engine {
        DatabaseEngine::PostgreSQL => ["extend_genre_enum", "alter_books_table"],
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => ["alter_books_table", "alter_genre_enum"],
    };
    assert_eq!(migration_names(&path)[3..], order);
    let of_enum = migration(&path, &renaming_values(engine, "genre"));
    assert!(
        of_enum.contains(r#"&[("books", "style"), ("books_genres", "value")]"#),
        "{of_enum}"
    );
    assert!(!of_enum.contains(r#"("books", "genre")"#), "{of_enum}");
}
on_every_engine!(a_value_renamed_with_its_column_names_the_column_as_it_is_by_then);

// The same with its table renamed: the list table follows, and both are
// named as they are once the tables' migrations ran.
fn a_value_renamed_with_its_table_names_the_table_as_it_is_by_then(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS
            .replace(
                r#"table: "books""#,
                r#"table: "library", changed_from: "books""#,
            )
            .replace(NOVEL.0, NOVEL.1),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    let written = migration_names(&path);
    let tables = ["rename_library_table", "rename_library_genres_table"];
    let order = match engine.engine {
        DatabaseEngine::PostgreSQL => ["extend_genre_enum", tables[0], tables[1]],
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => {
            [tables[0], tables[1], "alter_genre_enum"]
        }
    };
    assert_eq!(written[3..], order);
    let of_enum = migration(&path, &renaming_values(engine, "genre"));
    assert!(
        of_enum.contains(r#"&[("library", "genre"), ("library_genres", "value")]"#),
        "{of_enum}"
    );
    assert!(!of_enum.contains(r#"("books"#), "{of_enum}");
}
on_every_engine!(a_value_renamed_with_its_table_names_the_table_as_it_is_by_then);
