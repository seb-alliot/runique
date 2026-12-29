//! Enums: the stages of a run, and what each engine runs.
use super::{
    super::*,
    changed_column::SQLITE_CANNOT_MODIFY,
    created_columns::enum_column,
    key_actions::OWNER,
    statement_steps::{applied_models, both, steps, strings, write_and_run, written},
};

const BOOK_SHELF: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier] },
    { title: text [required], genre: choice [enum(Genre), required] } }"#;
const POEMS: &str = r#"model! { Poem, table: "poems", pk: id => i32, enums: { Style: [Ode, Epic] },
    { style: choice [enum(Style), required] } }"#;
const GONE: &str = r#"model! { Gone, table: "gone", pk: id => i32, enums: { Size: [Big, Small] },
    { size: choice [enum(Size), required] } }"#;
pub(super) const FRESH: &str = r#"model! { Fresh, table: "fresh", pk: id => i32, enums: { Mood: [Happy, Sad] },
    { mood: choice [enum(Mood), required] } }"#;

/// What an enum file runs on `engine`: PostgreSQL has a type to keep, the
/// others have text.
pub(super) fn on_postgres(engine: &TestEngine, steps: &[&str]) -> Vec<String> {
    match engine.engine {
        DatabaseEngine::PostgreSQL => strings(steps),
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => Vec::new(),
    }
}

// Every kind of file of a run, each in its place: the enums that are created,
// the enums that are renamed, the values added to an enum, the tables that
// are renamed, the tables, the values renamed in the rows of an enum kept as
// text, the tables that are dropped and the enums that go after them. Where
// the enum is an object of the database its values are renamed in it, with
// the ones it is given.
fn the_files_of_a_run_come_in_their_stages(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(
        &dir,
        &[
            ("books", BOOK_SHELF),
            ("poems", POEMS),
            ("gone", GONE),
            ("owner", OWNER),
        ],
        engine,
    );
    let before = written(&path).len();

    fs::remove_file(format!("{entities}/gone.rs")).unwrap();
    write_and_run(
        &entities,
        &path,
        &[
            (
                "books",
                &BOOK_SHELF.replace("Genre", "Category").replace(
                    "title: text [required],",
                    "title: text [required], note: text [nullable],",
                ),
            ),
            (
                "poems",
                &POEMS.replace(
                    "[Ode, Epic]",
                    r#"[Ballad [changed_from: "Ode"], Epic, Haiku]"#,
                ),
            ),
            ("fresh", FRESH),
            (
                "owner",
                &OWNER.replace(
                    r#"table: "owner","#,
                    r#"table: "keeper", changed_from: "owner","#,
                ),
            ),
        ],
        true,
        engine,
    );

    let files = written(&path)[before..].to_vec();
    let tables = [
        "rename_keeper_table",
        "create_fresh_table",
        "alter_books_table",
    ];
    let expected = match engine.engine {
        DatabaseEngine::PostgreSQL => [
            &[
                "create_mood_enum",
                "rename_category_enum",
                "extend_style_enum",
            ][..],
            &tables,
            &["drop_gone_table", "drop_size_enum"],
        ],
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => [
            &[
                "create_mood_enum",
                "rename_category_enum",
                "extend_style_enum",
            ][..],
            &tables,
            &["alter_style_enum", "drop_gone_table", "drop_size_enum"],
        ],
    };
    assert_eq!(files, expected.concat());
    let enum_file = |ending: &str| both(&migration(&path, ending));
    assert_eq!(
        enum_file("create_mood_enum"),
        (
            on_postgres(engine, &["create enum mood"]),
            on_postgres(engine, &["drop enum mood"])
        )
    );
    assert_eq!(
        enum_file("rename_category_enum"),
        (
            on_postgres(engine, &["rename enum genre category"]),
            on_postgres(engine, &["rename enum category genre"])
        )
    );
    let renamed = (
        strings(&["rename value style Ode Ballad"]),
        strings(&["rename value style Ballad Ode"]),
    );
    // A value that was added leaves on the way back, on every engine.
    let removed = strings(&["remove value style Haiku"]);
    match engine.engine {
        DatabaseEngine::PostgreSQL => assert_eq!(
            enum_file("extend_style_enum"),
            (
                [strings(&["add value style Haiku"]), renamed.0].concat(),
                [renamed.1, removed].concat()
            )
        ),
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => {
            assert_eq!(enum_file("extend_style_enum"), (vec![], removed));
            assert_eq!(enum_file("alter_style_enum"), renamed);
        }
    }
    assert_eq!(
        enum_file("drop_size_enum"),
        (
            on_postgres(engine, &["drop enum size"]),
            on_postgres(engine, &["create enum size"])
        )
    );
}
on_every_engine!(the_files_of_a_run_come_in_their_stages);

const BOOKS_OF_THREE: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier, Poesie] },
    { title: text [required], genre: choice [enum(Genre), required], genres: checkbox [enum(Genre)] } }"#;

// What the migrations of an enum hold for a value added, renamed or taken
// out, alone and together: added first, before the tables; then renamed, in
// the same file where the enum is an object of the database and after the
// tables where it is text; taken out last. `down` is that backwards, and
// takes the added value out on every engine. A value is renamed only when the model says so
// (`changed_from`); a value a column uses is taken out only when the model
// says which value its rows take. Merged, it is written on every engine, like
// a renamed one, with each place that holds it; its way back gives it back
// to the type on PostgreSQL.
fn the_values_of_an_enum_are_added_then_renamed_then_taken_out(engine: &TestEngine) {
    let places = r#"&[("books", "genre"), ("books_genres", "value")]"#;
    let rename = |from: &str, to: &str| format!(r#"rename value genre {from} {to}"#);
    let cases: [(&str, Vec<String>, Vec<String>); 4] = [
        (
            "[Roman, Policier, Poesie, Essai]",
            on_postgres(engine, &["add value genre Essai"]),
            strings(&["remove value genre Essai"]),
        ),
        (
            r#"[Novel [changed_from: "Roman"], Policier, Poesie]"#,
            vec![rename("Roman", "Novel")],
            vec![rename("Novel", "Roman")],
        ),
        (
            r#"[Roman [changed_from: "Poesie"], Policier]"#,
            strings(&["merge value genre Poesie Roman"]),
            on_postgres(engine, &["add value genre Poesie"]),
        ),
        (
            r#"[Novel [changed_from: "Roman"], Poesie [changed_from: "Policier"], Essai]"#,
            [
                on_postgres(engine, &["add value genre Essai"]),
                vec![rename("Roman", "Novel")],
                strings(&["merge value genre Policier Poesie"]),
            ]
            .concat(),
            [
                on_postgres(engine, &["add value genre Policier"]),
                vec![rename("Novel", "Roman")],
                strings(&["remove value genre Essai"]),
            ]
            .concat(),
        ),
    ];
    for (values, up_steps, down_steps) in cases {
        let dir = TempDir::new();
        let (entities, path) = applied_models(&dir, &[("book", BOOKS_OF_THREE)], engine);
        let after = BOOKS_OF_THREE.replace("[Roman, Policier, Poesie]", values);
        write_and_run(&entities, &path, &[("book", &after)], true, engine);

        // Its files in the order they run; their ways back, last first.
        let files: Vec<String> = ["extend_genre_enum", "alter_genre_enum"]
            .into_iter()
            .filter(|ending| written(&path).iter().any(|name| name == ending))
            .map(|ending| migration(&path, ending))
            .collect();
        assert_eq!(
            written(&path)
                .iter()
                .any(|name| name == "extend_genre_enum"),
            values.contains("Essai")
                || matches!(engine.engine, DatabaseEngine::PostgreSQL) && values.contains("Novel"),
            "{values}"
        );
        let up_found: Vec<String> = files.iter().flat_map(|file| both(file).0).collect();
        let down_found: Vec<String> = files.iter().rev().flat_map(|file| both(file).1).collect();
        assert_eq!(
            (up_found, down_found),
            (up_steps.clone(), down_steps),
            "{values}: {files:?}"
        );
        let up: String = files.iter().map(|file| up_and_down(file).0).collect();
        let down: String = files.iter().map(|file| up_and_down(file).1).collect();
        if up_steps.iter().any(|step| step.starts_with("rename")) {
            let rename_text = |from: &str, to: &str| {
                format!(
                    r#"runtime::rename_enum_value(manager, "genre", "{from}", "{to}", {places}).await?;"#
                )
            };
            assert!(up.contains(&rename_text("Roman", "Novel")), "{up}");
            assert!(down.contains(&rename_text("Novel", "Roman")), "{down}");
        }
        if values.contains("Essai") && matches!(engine.engine, DatabaseEngine::PostgreSQL) {
            assert!(
                up.contains(r#"runtime::add_enum_value(manager, "genre", "Essai").await?;"#),
                "{up}"
            );
        }
        if values.contains("Essai") {
            let former = r#"&["Roman", "Policier", "Poesie"]"#;
            assert!(
                down.contains(&format!(
                    r#"runtime::remove_enum_value(manager, self.name(), "genre", "Essai", {former}, {places}).await?;"#
                )),
                "{down}"
            );
        }
        if values.starts_with("[Roman [changed_from") {
            assert!(
                up.contains(&format!(
                    r#"runtime::merge_enum_value(manager, "genre", "Poesie", "Roman", {places}).await?;"#
                )),
                "{up}"
            );
        }
        if up_steps.is_empty() {
            assert!(up.contains("Nothing to run on this engine"), "{up}");
        }
    }
}
on_every_engine!(the_values_of_an_enum_are_added_then_renamed_then_taken_out);

// A column that becomes an enum, or stops being one, changes type like any
// other: its rows are cast, in its own direction. Entering needs the enum, created
// by its own file before the table's; leaving is followed by the file that
// drops it.
fn a_column_entering_or_leaving_an_enum_is_cast_both_ways(engine: &TestEngine) {
    let plain_column = r#"model! { Mug, table: "mug", pk: id => i32, { mood: text [required], } }"#;
    let enum_column_model = r#"model! { Mug, table: "mug", pk: id => i32, enums: { Mood: [Happy, Sad] }, { mood: choice [enum(Mood), required] } }"#;
    let to_enum = format!(
        "                        .modify_column({}.using(Expr::col(Alias::new(\"mood\")).cast_as(Alias::new(\"Mood\"))))\n",
        enum_column("mood", "")
    );
    let to_text = "                        .modify_column(ColumnDef::new(Alias::new(\"mood\")).string().using(Expr::col(Alias::new(\"mood\")).cast_as(Alias::new(\"text\"))))\n";

    let dir = TempDir::new();
    let (entities, path) = applied_models(&dir, &[("mug", plain_column)], engine);
    let before = written(&path).len();
    write_and_run(
        &entities,
        &path,
        &[("mug", enum_column_model)],
        true,
        engine,
    );
    assert_eq!(
        written(&path)[before..],
        ["create_mood_enum", "alter_mug_table"]
    );
    let entering = migration(&path, "alter_mug_table");
    let (up, down) = up_and_down(&entering);
    const CHANGED: &str = "modify column mood";
    assert_eq!(steps(up), [CHANGED; 4]);
    assert_eq!(steps(down), [CHANGED; 4]);
    assert!(up.contains(&to_enum), "{up}");
    assert!(down.contains(to_text), "{down}");
    assert!(up.contains(SQLITE_CANNOT_MODIFY) && down.contains(SQLITE_CANNOT_MODIFY));

    let dir = TempDir::new();
    let (entities, path) = applied_models(&dir, &[("mug", enum_column_model)], engine);
    let before = written(&path).len();
    write_and_run(&entities, &path, &[("mug", plain_column)], true, engine);
    // The cast comes before the type goes.
    assert_eq!(
        written(&path)[before..],
        ["alter_mug_table", "drop_mood_enum"]
    );
    let leaving = migration(&path, "alter_mug_table");
    let (up, down) = up_and_down(&leaving);
    assert_eq!(steps(up), [CHANGED; 4]);
    assert_eq!(steps(down), [CHANGED; 4]);
    assert!(up.contains(to_text), "{up}");
    assert!(down.contains(&to_enum), "{down}");
}
on_every_engine!(a_column_entering_or_leaving_an_enum_is_cast_both_ways);
