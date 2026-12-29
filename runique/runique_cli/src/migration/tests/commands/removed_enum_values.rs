//! A value taken out of an enum.
use std::fs;

use super::{
    super::*,
    enum_migrations::{
        BOOKS, NOVEL_DECLARED, books_applied, migration, migration_names, renaming_values,
    },
    extend_enums::USERS_STATUT,
    renamed_tables::{BOOK_GENRES, up_and_down},
    test_engines::{TestEngine, nothing_applied, run_on},
    waiting_replaced::{applied, everything, project},
};
use crate::atomic::tests::TempDir;

/// The refusal of `makemigrations` for `value` leaving `enum_name`, while
/// `columns` (`table.column`) use it: the message names them all, and the
/// refusal is about the enum.
fn assert_value_refused(error: &anyhow::Error, value: &str, enum_name: &str, columns: &[&str]) {
    let message = error.to_string();
    assert!(message.contains(value), "{message}");
    assert!(message.contains(enum_name), "{message}");
    for column in columns {
        assert!(message.contains(column), "{column}: {message}");
    }
    assert_eq!(
        crate::utils::Refusal::about_of(error),
        [crate::utils::About::Enum(enum_name.to_string())]
    );
}

// A value that leaves an enum a column uses, with no word on what its rows
// become, stops the run: with or without `--force`, and nothing is written.
// Every column of the enum is named, the list table's included. The default
// of a field is not a replacement. The other side, the same removal said by
// `changed_from`, is written, and not refused.
fn a_value_taken_out_while_a_column_uses_it_is_refused_even_forced(engine: &TestEngine) {
    let with_default = BOOKS.replace(
        "genre: choice [enum(Genre), required]",
        r#"genre: choice [enum(Genre), required, default: "Roman"]"#,
    );
    assert_ne!(with_default, BOOKS);
    for before in [BOOKS, with_default.as_str()] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        nothing_applied(engine);
        fs::write(format!("{entities}/book.rs"), before).unwrap();
        run_on(&entities, &path, false, engine).unwrap();
        applied(&entities, &path, engine);
        fs::write(
            format!("{entities}/book.rs"),
            before.replace("[Roman, Policier]", "[Roman]"),
        )
        .unwrap();
        let kept = everything(&dir);
        let modules = lib_modules(&path).unwrap();

        for force in [false, true] {
            let error = run_on(&entities, &path, force, engine).unwrap_err();
            assert_value_refused(
                &error,
                "Policier",
                "genre",
                &["books.genre", "books_genres.value"],
            );
            assert_eq!(everything(&dir), kept, "force: {force}");
            assert_eq!(lib_modules(&path).unwrap(), modules, "force: {force}");
        }

        fs::write(
            format!("{entities}/book.rs"),
            before.replace("[Roman, Policier]", r#"[Roman [changed_from: "Policier"]]"#),
        )
        .unwrap();
        run_on(&entities, &path, true, engine).unwrap();
        assert_eq!(lib_modules(&path).unwrap().len(), modules.len() + 1);
    }
}
on_every_engine!(a_value_taken_out_while_a_column_uses_it_is_refused_even_forced);

// The enum of a list field only: its table's `value` column is the one that
// uses it, and the refusal names it.
fn a_value_used_by_a_list_table_only_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/book.rs"), BOOK_GENRES).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOK_GENRES.replace("[Roman, Policier]", "[Roman]"),
    )
    .unwrap();
    let kept = everything(&dir);

    let error = run_on(&entities, &path, true, engine).unwrap_err();

    assert_value_refused(&error, "Policier", "genre", &["books_genres.value"]);
    assert_eq!(everything(&dir), kept);
}
on_every_engine!(a_value_used_by_a_list_table_only_is_refused);

// The enum of an `extend!{}` block counts like one of a model.
fn a_value_taken_out_of_the_enum_of_an_extension_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/users_ext.rs"), USERS_STATUT).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(
        format!("{entities}/users_ext.rs"),
        USERS_STATUT.replace("[Actif, Inactif]", "[Actif]"),
    )
    .unwrap();
    let kept = everything(&dir);

    let error = run_on(&entities, &path, true, engine).unwrap_err();

    assert_value_refused(&error, "Inactif", "statut", &["eihwaz_users.statut"]);
    assert_eq!(everything(&dir), kept);

    fs::write(
        format!("{entities}/users_ext.rs"),
        USERS_STATUT.replace("[Actif, Inactif]", r#"[Actif [changed_from: "Inactif"]]"#),
    )
    .unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(migration_names(&path).last().unwrap(), "alter_statut_enum");
}
on_every_engine!(a_value_taken_out_of_the_enum_of_an_extension_is_refused);

// Merged into a value the enum had: the migration hands both to the
// `runtime`, with every column of the enum. No rename is written, and no
// value is added.
fn a_merged_value_is_written_with_the_value_its_rows_take(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", r#"[Roman [changed_from: "Policier"]]"#),
    )
    .unwrap();

    run_on(&entities, &path, true, engine).unwrap();

    let of_enum = migration(&path, "alter_genre_enum");
    let (up, down) = up_and_down(&of_enum);
    assert!(
        up.contains(
            r#"runtime::merge_enum_value(manager, "genre", "Policier", "Roman", &[("books", "genre"), ("books_genres", "value")]).await?;"#
        ),
        "{up}"
    );
    assert!(
        !up.contains("rename_enum_value") && !up.contains("add_enum_value"),
        "{up}"
    );
    assert_eq!(
        down.contains(r#"add_enum_value(manager, "genre", "Policier")"#),
        matches!(engine.engine, DatabaseEngine::PostgreSQL),
        "{down}"
    );
}
on_every_engine!(a_merged_value_is_written_with_the_value_its_rows_take);

// Declared toward a value that is new, it is a rename of the value, with
// every place of the enum, and neither a removal nor an addition.
fn a_value_changed_from_another_is_a_rename_and_nothing_else(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", NOVEL_DECLARED),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    let of_enum = migration(&path, &renaming_values(engine, "genre"));
    let (up, down) = up_and_down(&of_enum);
    assert!(
        up.contains(
            r#"runtime::rename_enum_value(manager, "genre", "Roman", "Novel", &[("books", "genre"), ("books_genres", "value")]).await?;"#
        ),
        "{up}"
    );
    assert!(
        down.contains(r#"runtime::rename_enum_value(manager, "genre", "Novel", "Roman","#),
        "{down}"
    );
    assert!(
        !up.contains("WARNING") && !up.contains("add_enum_value"),
        "{up}"
    );
}
on_every_engine!(a_value_changed_from_another_is_a_rename_and_nothing_else);

// Nothing guesses a rename from the place: the value changed with no
// declaration is a value taken out, which a column uses, so refused; the
// declaration is what makes it a rename.
fn a_value_changed_without_saying_so_is_refused_not_renamed(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", "[Novel, Policier]"),
    )
    .unwrap();
    let kept = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine).unwrap_err();
        assert_value_refused(
            &error,
            "Roman",
            "genre",
            &["books.genre", "books_genres.value"],
        );
        assert_eq!(everything(&dir), kept, "force: {force}");
    }
}
on_every_engine!(a_value_changed_without_saying_so_is_refused_not_renamed);
