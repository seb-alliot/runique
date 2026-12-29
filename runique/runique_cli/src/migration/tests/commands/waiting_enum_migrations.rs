//! An enum's migration still waiting.
use std::fs;

use super::{
    super::*,
    enum_migrations::{BOOKS, books_applied, migration, migration_names, renaming_values},
    enums_beside_other_changes::NOVEL,
    starting_points::with_migrations,
    test_engines::{TestEngine, run_on},
    waiting_replaced::applied,
};
use crate::atomic::tests::TempDir;

// The enum changed again before `migration up`: its waiting migration is
// replaced. Applied, nothing more is written for it.
fn a_waiting_migration_of_an_enum_is_replaced_by_the_next_run(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace(NOVEL.0, NOVEL.1),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let first = migration(&path, &renaming_values(engine, "genre"));
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );

    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace(NOVEL.0, r#"[Story [changed_from: "Roman"], Policier]"#),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let second = migration(&path, &renaming_values(engine, "genre"));
    assert!(second.contains("Story"), "{second}");
    assert_eq!(migration_names(&path).len(), 4);

    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace(NOVEL.0, NOVEL.1),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(migration(&path, &renaming_values(engine, "genre")), first);
    applied(&entities, &path, engine);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(a_waiting_migration_of_an_enum_is_replaced_by_the_next_run);

// Two migrations of an enum from the same point were written in parallel:
// refused, naming the enum and both. A table, an extension and an enum of
// one name are three things, and each may start from `none`.
#[test]
fn two_migrations_of_an_enum_from_the_same_point_are_refused() {
    let (create, a, b) = (
        "m20260101_000000_create_genre_enum",
        "m20260102_000000_alter_genre_enum",
        "m20260103_000000_alter_genre_enum",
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
            &[format!("genre: {a}, {b}")]
        )
    );
    assert_eq!(
        crate::utils::Refusal::about_of(&error),
        [crate::utils::About::Enum("genre".to_string())]
    );

    let dir = TempDir::new();
    let path = with_migrations(
        &dir,
        &[
            (create, Some("none")),
            ("m20260101_000000_create_genre_table", Some("none")),
            ("m20260101_000000_extend_genre_table", Some("none")),
            (a, Some(create)),
            ("m20260103_000000_rename_category_enum", Some("none")),
            (
                "m20260104_000000_alter_category_enum",
                Some("m20260103_000000_rename_category_enum"),
            ),
        ],
    );
    check_parallel(&path).unwrap();
}
