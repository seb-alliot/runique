//! Written from cargo-mutants survivors (2026-12-06): the order of the
//! questions and what each one lists, the type changes the answers carry,
//! and the entity files a cut run is taken back in.
use super::*;

const A_USERS: &str = r#"model! { User, table: "a_users", pk: id => i32, { username: text [required], email: text [required], } }"#;
const A_USERS_NO_EMAIL: &str =
    r#"model! { User, table: "a_users", pk: id => i32, { username: text [required], } }"#;
const Z_POSTS: &str =
    r#"model! { Post, table: "z_posts", pk: id => i32, { title: text [nullable], } }"#;
const Z_POSTS_REQUIRED: &str =
    r#"model! { Post, table: "z_posts", pk: id => i32, { title: text [required], } }"#;

/// `makemigrations` with a console that lets through the tables of `yes`
/// and refuses any other; with each table it was asked about, in order, and
/// the elements it was shown.
fn run_recording(
    entities: &str,
    path: &str,
    engine: &TestEngine,
    yes: &[&str],
) -> (Result<()>, Vec<(String, Vec<DestructiveItem>)>) {
    use std::sync::{Arc, Mutex};

    use crate::migration::utils::treat::destructive::validate::Console;
    let url = engine.url.clone();
    let metadata = metadata_with(engine.features);
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&asked);
    let yes: Vec<String> = yes.iter().map(|table| table.to_string()).collect();
    let console = Console::Ask(Box::new(move |table: &str, items: &[DestructiveItem]| {
        seen.lock()
            .unwrap()
            .push((table.to_string(), items.to_vec()));
        yes.iter().any(|known| known == table)
    }));
    let done = block_on(
        BuilderMaster::new()
            .env(move |key: &str| (key == "DATABASE_URL").then(|| url.clone()))
            .cargo(move || Ok(metadata))
            .console(console)
            .execute(
                Command::MakeMigrations { force: false },
                Some(paths(entities, path)),
            ),
    );
    let asked = asked.lock().unwrap().clone();
    (done, asked)
}

// `a_users` loses a column (the file of a table by name comes first) and
// `z_posts` becomes required (a change of column goes before a drop of
// column in the order of the actions): the questions follow the files, and
// each one shows what its own table loses.
fn the_questions_follow_the_order_of_the_files_and_show_their_own_table(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), A_USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), Z_POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/user.rs"), A_USERS_NO_EMAIL).unwrap();
    fs::write(format!("{entities}/post.rs"), Z_POSTS_REQUIRED).unwrap();

    let (done, asked) = run_recording(&entities, &path, engine, &["a_users", "z_posts"]);
    done.unwrap();

    assert_eq!(
        asked,
        [
            (
                "a_users".to_string(),
                vec![DestructiveItem::DropColumn {
                    table: "a_users".into(),
                    column: "email".into(),
                }]
            ),
            (
                "z_posts".to_string(),
                vec![DestructiveItem::MakeRequired {
                    table: "z_posts".into(),
                    column: "title".into(),
                }]
            ),
        ]
    );
}
on_every_engine!(the_questions_follow_the_order_of_the_files_and_show_their_own_table);

// `migration up` was cut while it took a `changed_from` out of an entity
// file: the journal of the migrations folder names the file of the entities
// folder, and the repair that starts the next run puts it back.
fn an_entity_file_a_cut_run_rewrote_is_put_back_before_the_next_run(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs.runique-bak"), A_USERS).unwrap();
    fs::write(format!("{entities}/user.rs.runique-tmp"), "// cleared").unwrap();
    fs::write(format!("{entities}/user.rs"), "// cleared").unwrap();
    fs::write(
        format!("{path}/.runique-journal"),
        r#"{"placed":false,"files":[{"path":"user.rs","existed":true,"beside":true}],"dirs":[]}"#,
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        fs::read_to_string(format!("{entities}/user.rs")).unwrap(),
        A_USERS
    );
    let leftovers: Vec<String> = dir
        .entries()
        .into_iter()
        .filter(|entry| entry.contains(".runique-"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}
on_every_engine!(an_entity_file_a_cut_run_rewrote_is_put_back_before_the_next_run);

// The answers hand on the type changes nothing migrates, for the run to
// tell them once its files are written.
#[test]
fn the_answers_carry_the_type_changes_that_are_not_migrated() {
    let model = |ty: &str| {
        crate::migration::parse_model_from_source(&format!(
            r#"model! {{ Mix, table: "mix", pk: id => i32, {{ amount: {ty} [required] }} }}"#
        ))
        .unwrap()
        .unwrap()
        .schema
    };
    let on = |now: &str, before: &str| {
        answers_of(
            &ReadState {
                models: vec![model(now)],
                snapshots: vec![model(before)],
                ..ReadState::default()
            },
            KeySupport::InPlace,
        )
        .unwrap()
    };

    let changed = on("bigint", "int");
    assert_eq!(changed.unmigrated_types.len(), 1, "{changed:?}");
    assert!(
        changed.unmigrated_types[0].contains("mix.amount"),
        "{:?}",
        changed.unmigrated_types
    );
    assert!(on("int", "int").unmigrated_types.is_empty());
}
