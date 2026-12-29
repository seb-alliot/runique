//! An enum that goes, an enum that comes back.
use std::{fs, path::Path};

use super::{
    super::*,
    enum_migrations::{BOOKS, books_applied, genre_recorded, migration, migration_names},
    enums_beside_other_changes::NOVEL,
    renamed_tables::up_and_down,
    test_engines::{TestEngine, run_on},
    waiting_replaced::{USERS, applied},
};
use crate::{atomic::tests::TempDir, migration::builder_data::read::collect_data::snapshots::*};

// The columns of the enum leave a table that stays: once applied, no table
// uses the enum any more, and its snapshot goes.
fn an_enum_whose_columns_left_their_table_loses_its_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        r#"model! { Book, table: "books", pk: id => i32, { title: text [required] } }"#,
    )
    .unwrap();

    run_on(&entities, &path, true, engine).unwrap();
    assert!(genre_recorded(&path).is_some());
    applied(&entities, &path, engine);

    assert_eq!(genre_recorded(&path), None);
    assert!(Path::new(&snapshot_file_path(&path, "books")).exists());
}
on_every_engine!(an_enum_whose_columns_left_their_table_loses_its_snapshot);

// A table dropped after its enum was given a value: on the way back the
// enum is created again with the values it has now, the added one included.
fn a_dropped_table_brings_its_enum_back_with_the_values_it_has(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace(NOVEL.0, "[Roman, Policier, Essai]"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::remove_file(format!("{entities}/book.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();

    // The enum has its own file, the last in `up` and the first in `down`.
    assert_eq!(migration_names(&path).last().unwrap(), "drop_genre_enum");
    let dropping = migration(&path, "drop_genre_enum");
    let (up, down) = up_and_down(&dropping);
    let of_type = matches!(engine.engine, DatabaseEngine::PostgreSQL);
    assert_eq!(
        up.contains(r#"runtime::drop_enum_type(manager, "genre").await?;"#),
        of_type,
        "{dropping}"
    );
    assert_eq!(
        down.contains(
            r#"runtime::create_enum_type(manager, "genre", &["Roman", "Policier", "Essai"]).await?;"#
        ),
        of_type,
        "{dropping}"
    );
}
on_every_engine!(a_dropped_table_brings_its_enum_back_with_the_values_it_has);
