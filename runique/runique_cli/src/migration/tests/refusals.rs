//! What `makemigrations` refuses, and why: every refusal is checked by the
//! key of the message it ends with, never by `is_err()` alone, and a refusal
//! leaves the project as it was. The messages the command only prints
//! (`println!`, `eprintln!`) can't be read from a test: they are checked by
//! what they report, in the files written or not.
use runique_i18n::keys::cli::makemigrations::error as key;
use sea_orm::{ActiveModelTrait, EntityTrait, Schema, Set};
use sea_orm_migration::seaql_migrations;

use super::*;
use crate::utils::{About, Refusal};

/// The command through the master, on `url`, for a project cargo describes as
/// `metadata`.
fn run_raw(url: &str, metadata: String, entities: &str, path: &str, force: bool) -> Result<()> {
    let url = url.to_string();
    block_on(
        BuilderMaster::new()
            .env(move |name: &str| (name == "DATABASE_URL").then(|| url.clone()))
            .cargo(move || Ok(metadata))
            .execute(
                Command::MakeMigrations { force },
                Some(paths(entities, path)),
            ),
    )
}

/// What a message says before and after its one argument.
fn around(key: &str) -> (String, String) {
    let told = tf(key, &["@@"]);
    let (before, after) = told.split_once("@@").expect("a message with an argument");
    (before.to_string(), after.to_string())
}

// ── The project, before anything is read ─────────────────────────────────────

// Whatever cargo says that doesn't show `runique` with its features, the
// command stops with the same message, before it reads or writes a file.
fn a_project_without_runique_is_refused_before_anything_is_written(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    let before = dir.entries();
    let features = serde_json::json!(engine.features);

    let descriptions = [
        serde_json::json!({
            "packages": [{ "name": "serde", "id": "a" }],
            "resolve": { "nodes": [{ "id": "a", "features": features }] },
        }),
        serde_json::json!({
            "packages": [{ "name": "runique", "id": "r" }],
            "resolve": { "nodes": [{ "id": "other", "features": features }] },
        }),
        serde_json::json!({
            "packages": [{ "name": "runique", "id": "r" }],
            "resolve": { "nodes": [{ "id": "r" }] },
        }),
        serde_json::json!({
            "packages": [{ "name": "runique" }],
            "resolve": { "nodes": [{ "id": "r", "features": features }] },
        }),
        serde_json::json!({ "packages": [{ "name": "runique", "id": "r" }] }),
        serde_json::json!({}),
    ];
    for description in descriptions {
        let error = run_raw(
            &engine.url,
            description.to_string(),
            &entities,
            &path,
            false,
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            t(runique_i18n::keys::cli::master::error::PROJECT_PK_NO_RUNIQUE),
            "{description}"
        );
        assert_eq!(dir.entries(), before, "{description}");
    }

    // The same project, described whole.
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);
}
on_every_engine!(a_project_without_runique_is_refused_before_anything_is_written);

// What cargo answers is not JSON: its text is told, and nothing is written.
fn an_answer_of_cargo_that_is_not_json_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    let before = dir.entries();
    let (head, tail) = around(runique_i18n::keys::cli::master::error::PROJECT_PK_CARGO);

    for answer in ["not json", "", "{\"packages\": [", "[1, 2"] {
        let error = run_raw(&engine.url, answer.to_string(), &entities, &path, false).unwrap_err();
        let told = error.to_string();
        assert!(told.starts_with(&head), "{answer:?}: {told}");
        assert!(told.ends_with(&tail), "{answer:?}: {told}");
        assert!(told.len() > head.len() + tail.len(), "{answer:?}: no cause");
        assert_eq!(dir.entries(), before, "{answer:?}");
    }
}
on_every_engine!(an_answer_of_cargo_that_is_not_json_is_refused);

// A migration recorded by the database that `lib.rs` doesn't name: the
// command stops, naming every one of them, and writes nothing. Once `lib.rs`
// names them, it goes on.
fn a_migration_the_database_knows_and_lib_does_not_is_refused(engine: &TestEngine) {
    const KNOWN: &str = "m20260101_000000_create_notes_table";
    const OTHER: &str = "m20250101_000000_create_tags_table";

    let dir = TempDir::new();
    let url = engine.url.clone();
    let record = |versions: &'static [&'static str]| {
        block_on(async {
            let db = sea_orm::Database::connect(&url).await.unwrap();
            let mut table = Schema::new(db.get_database_backend())
                .create_table_from_entity(seaql_migrations::Entity);
            table.if_not_exists();
            db.execute(&table).await.unwrap();
            seaql_migrations::Entity::delete_many()
                .exec(&db)
                .await
                .unwrap();
            for version in versions {
                seaql_migrations::ActiveModel {
                    version: Set(version.to_string()),
                    applied_at: Set(0),
                }
                .insert(&db)
                .await
                .unwrap();
            }
            db.close().await.unwrap();
        });
    };

    let (entities, path) = project(&dir);
    fs::write(format!("{path}/lib.rs"), initial_lib()).unwrap();
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    record(&[KNOWN, OTHER]);
    let before = dir.entries();

    let metadata = metadata_with(engine.features);
    let error = run_raw(&url, metadata.clone(), &entities, &path, false).unwrap_err();
    assert_eq!(
        error.to_string(),
        tf(
            key::APPLIED_UNKNOWN,
            &[format!("{OTHER}\n  {KNOWN}").as_str()]
        )
    );
    assert_eq!(dir.entries(), before);

    // One of the two named by `lib.rs`: only the other is told.
    fs::write(
        format!("{path}/lib.rs"),
        format!("mod {KNOWN};\n{}", initial_lib()),
    )
    .unwrap();
    fs::write(format!("{path}/{KNOWN}.rs"), "// by hand").unwrap();
    let error = run_raw(&url, metadata.clone(), &entities, &path, false).unwrap_err();
    assert_eq!(error.to_string(), tf(key::APPLIED_UNKNOWN, &[OTHER]));

    // Both named: the command goes on.
    fs::write(
        format!("{path}/lib.rs"),
        format!("mod {OTHER};\nmod {KNOWN};\n{}", initial_lib()),
    )
    .unwrap();
    fs::write(format!("{path}/{OTHER}.rs"), "// by hand").unwrap();
    let outcome = run_raw(&url, metadata, &entities, &path, false);
    record(&[]);
    outcome.unwrap();
    assert_eq!(generated(&path).len(), 3);
}
on_every_engine!(a_migration_the_database_knows_and_lib_does_not_is_refused);

// ── The entities: what is read, and what can't be ────────────────────────────

fn a_missing_entities_folder_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::remove_dir(&entities).unwrap();
    let before = dir.entries();

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine).unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(key::CANNOT_READ_DIRECTORY, &[entities.as_str()]),
            "force: {force}"
        );
        assert_eq!(Refusal::about_of(&error), [About::File(entities.clone())]);
        assert_eq!(dir.entries(), before, "force: {force}");
    }

    fs::create_dir(&entities).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
}
on_every_engine!(a_missing_entities_folder_is_refused);

// Bytes that are not text in a `.rs` of the entities: the file is named. In
// a file that is not Rust they are never read. `mod.rs` is read after the
// models, to declare them: refused next, by its name.
fn a_file_that_cannot_be_read_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/notes.txt"), [0xff, 0xfe, 0xfd]).unwrap();
    fs::write(format!("{entities}/mod.rs"), [0xff, 0xfe, 0xfd]).unwrap();
    fs::write(format!("{entities}/broken.rs"), [0xff, 0xfe, 0xfd]).unwrap();
    let before = dir.entries();

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine).unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(key::CANNOT_READ_FILE, &[shown_in(&entities, "broken.rs")]),
            "force: {force}"
        );
        assert_eq!(
            Refusal::about_of(&error),
            [About::File(shown_in(&entities, "broken.rs"))]
        );
        assert_eq!(dir.entries(), before, "force: {force}");
    }

    fs::remove_file(format!("{entities}/broken.rs")).unwrap();
    let error = run_on(&entities, &path, false, engine).unwrap_err();
    assert_eq!(
        error.to_string(),
        tf(key::CANNOT_READ_FILE, &[shown_in(&entities, "mod.rs")])
    );

    fs::write(format!("{entities}/mod.rs"), "pub mod user;\n").unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);
}
on_every_engine!(a_file_that_cannot_be_read_is_refused);

// Not Rust, or a `model!` that says nothing valid: the file is named, with
// the reason one level down. A file without a `model!` is not a model.
fn a_model_that_cannot_be_read_is_refused(engine: &TestEngine) {
    for (source, reason) in [
        ("fn broken( {", "syntax"),
        ("model! { User }", "model"),
        ("model! { }", "empty model"),
    ] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(format!("{entities}/user.rs"), USERS).unwrap();
        fs::write(format!("{entities}/bad.rs"), source).unwrap();
        let before = dir.entries();

        for force in [false, true] {
            let error = run_on(&entities, &path, force, engine).unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(key::INVALID_MODEL, &[shown_in(&entities, "bad.rs")]),
                "{reason}, force: {force}"
            );
            assert!(error.chain().count() > 1, "{reason}: no cause");
            assert_eq!(
                Refusal::about_of(&error),
                [About::File(shown_in(&entities, "bad.rs"))],
                "{reason}"
            );
            assert_eq!(dir.entries(), before, "{reason}, force: {force}");
        }

        fs::write(format!("{entities}/bad.rs"), "fn main() {}").unwrap();
        run_on(&entities, &path, false, engine).unwrap();
        assert_eq!(generated(&path).len(), 1, "{reason}");
    }
}
on_every_engine!(a_model_that_cannot_be_read_is_refused);

// One model per file: the count is told under the name of the file.
fn two_models_in_one_file_are_refused(engine: &TestEngine) {
    let other = POSTS.replace("Post", "Other").replace("posts", "others");
    let third = POSTS.replace("Post", "Third").replace("posts", "thirds");
    for (source, count) in [
        (format!("{USERS}\n{other}"), 2),
        (format!("{USERS}\n{other}\n{third}"), 3),
    ] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(format!("{entities}/both.rs"), source).unwrap();
        let before = dir.entries();

        for force in [false, true] {
            let error = run_on(&entities, &path, force, engine).unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(key::INVALID_MODEL, &[shown_in(&entities, "both.rs")]),
                "{count}, force: {force}"
            );
            assert_eq!(
                error.root_cause().to_string(),
                tf(key::MODELS_IN_ONE_FILE, &[count]),
                "{count}, force: {force}"
            );
            assert_eq!(
                Refusal::about_of(&error),
                [About::File(shown_in(&entities, "both.rs"))]
            );
            assert_eq!(dir.entries(), before, "{count}, force: {force}");
        }
    }

    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
}
on_every_engine!(two_models_in_one_file_are_refused);

// An `extend!` the DSL can't read: refused by its file, like a `model!`.
fn an_extend_that_cannot_be_read_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/profile.rs"), "extend! { }").unwrap();
    let before = dir.entries();

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine).unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(key::INVALID_EXTEND, &[shown_in(&entities, "profile.rs")]),
            "force: {force}"
        );
        assert!(error.chain().count() > 1, "no cause");
        assert_eq!(
            Refusal::about_of(&error),
            [About::File(shown_in(&entities, "profile.rs"))]
        );
        assert_eq!(dir.entries(), before, "force: {force}");
    }

    fs::write(format!("{entities}/profile.rs"), PROFILE_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
}
on_every_engine!(an_extend_that_cannot_be_read_is_refused);

// ── The snapshots: read the same way, whatever folder they are in ────────────

/// A project whose `snapshots` folder holds `files`: its entities folder
/// (with one model) and its `migration/src`.
fn project_with_snapshots(dir: &TempDir, files: &[(&str, &str)]) -> (String, String) {
    let path = with_snapshots(dir, files);
    let entities = dir.join("entities");
    fs::create_dir_all(&entities).unwrap();
    fs::write(entities.join("user.rs"), USERS).unwrap();
    (entities.to_str().unwrap().to_string(), path)
}

fn a_snapshot_that_is_not_one_is_refused_by_its_path(engine: &TestEngine) {
    for name in ["menus.rs", "runique/eihwaz_users.rs", "enums/genre.rs"] {
        for content in ["fn broken( {", "fn main() {}"] {
            let dir = TempDir::new();
            let (entities, path) = project_with_snapshots(&dir, &[(name, content)]);
            let before = dir.entries();
            let shown = shown_snapshot(&path, name);

            for force in [false, true] {
                let error = run_on(&entities, &path, force, engine).unwrap_err();
                assert_eq!(
                    error.to_string(),
                    tf(key::SNAPSHOT_UNREADABLE, &[shown.as_str()]),
                    "{name}: {content}, force: {force}"
                );
                assert_eq!(
                    Refusal::about_of(&error),
                    [About::File(shown.clone())],
                    "{name}: {content}"
                );
                assert_eq!(dir.entries(), before, "{name}: {content}");
            }
        }
    }
}
on_every_engine!(a_snapshot_that_is_not_one_is_refused_by_its_path);

// A snapshot is named after what it describes, a table or an enum.
fn a_snapshot_named_after_something_else_is_refused(engine: &TestEngine) {
    let plats = generate_snapshot_file(&schema("plats", &[]));
    let mood = generate_enum_snapshot_file(&ParsedEnum {
        name: "genre".to_string(),
        values: vec!["Roman".to_string()],
        places: Vec::new(),
        changes: Vec::new(),
    });

    for (name, content, expected, about) in [
        (
            "menus.rs",
            plats.as_str(),
            (key::SNAPSHOT_MISNAMED, "plats"),
            About::Table("plats".to_string()),
        ),
        (
            "runique/eihwaz_users.rs",
            plats.as_str(),
            (key::SNAPSHOT_MISNAMED, "plats"),
            About::Table("plats".to_string()),
        ),
        (
            "enums/mood.rs",
            mood.as_str(),
            (key::ENUM_SNAPSHOT_MISNAMED, "genre"),
            About::Enum("genre".to_string()),
        ),
    ] {
        let dir = TempDir::new();
        let (entities, path) = project_with_snapshots(&dir, &[(name, content)]);
        let before = dir.entries();
        let shown = shown_snapshot(&path, name);

        for force in [false, true] {
            let error = run_on(&entities, &path, force, engine).unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(expected.0, &[shown.as_str(), expected.1]),
                "{name}, force: {force}"
            );
            assert_eq!(
                Refusal::about_of(&error),
                std::slice::from_ref(&about),
                "{name}"
            );
            assert_eq!(dir.entries(), before, "{name}, force: {force}");
        }
    }
}
on_every_engine!(a_snapshot_named_after_something_else_is_refused);

// A folder named `x.rs` among the snapshots, of a model (in `tables/` or in
// the former folder), of an extension or of an enum: the command stops by its
// name.
fn a_folder_named_like_a_snapshot_stops_the_command(engine: &TestEngine) {
    for folder in [
        "snapshots/tables",
        "snapshots",
        "snapshots/runique",
        "snapshots/enums",
    ] {
        let dir = TempDir::new();
        let (entities, path) = project_with_snapshots(&dir, &[]);
        let archive = dir.join("src").join(folder).join("archive.rs");
        fs::create_dir_all(&archive).unwrap();
        let before = dir.entries();

        for force in [false, true] {
            let error = run_on(&entities, &path, force, engine).unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(
                    key::FOLDER_NAMED_RS,
                    &[shown_in(&format!("{path}/{folder}"), "archive.rs")]
                ),
                "{folder}, force: {force}"
            );
            assert_eq!(
                Refusal::about_of(&error),
                [About::File(shown_in(
                    &format!("{path}/{folder}"),
                    "archive.rs"
                ))],
                "{folder}"
            );
            assert_eq!(dir.entries(), before, "{folder}, force: {force}");
        }

        fs::remove_dir(&archive).unwrap();
        run_on(&entities, &path, false, engine).unwrap();
        assert_eq!(generated(&path).len(), 1, "{folder}");
    }
}
on_every_engine!(a_folder_named_like_a_snapshot_stops_the_command);

// Read by the parser itself, a snapshot that can't be is told apart: not
// found, not Rust, not a table. The command hides it behind the path of the
// file (`SNAPSHOT_UNREADABLE`, above).
#[test]
fn a_snapshot_file_says_what_is_wrong_with_it() {
    let dir = TempDir::new();
    let file = |name: &str, content: &str| {
        let path = dir.join(name);
        fs::write(&path, content).unwrap();
        path.display().to_string()
    };
    let syntax = syn::parse_str::<syn::File>("fn broken( {").unwrap_err();

    let missing = dir.join("nowhere.rs").display().to_string();
    let error = parse_create_file(&missing).unwrap_err();
    assert_eq!(
        error.to_string(),
        tf(key::CANNOT_READ_FILE, &[missing.as_str()])
    );
    assert!(error.chain().count() > 1, "the cause of the system");
    assert_eq!(Refusal::about_of(&error), [About::File(missing.clone())]);

    let broken = file("broken.rs", "fn broken( {");
    assert_eq!(
        Refusal::about_of(&parse_create_file(&broken).unwrap_err()),
        [About::File(broken.clone())]
    );
    assert_eq!(
        format!("{:#}", parse_create_file(&broken).unwrap_err()),
        format!(
            "{}: {}",
            tf(key::CANNOT_PARSE, &[broken.as_str()]),
            tf(key::PARSE_ERROR, &[&syntax])
        )
    );

    let no_table = file("no_table.rs", "fn main() {}");
    assert_eq!(
        format!("{:#}", parse_create_file(&no_table).unwrap_err()),
        format!(
            "{}: {}",
            tf(key::CANNOT_PARSE, &[no_table.as_str()]),
            t(key::CANNOT_EXTRACT_TABLE_NAME)
        )
    );

    let whole = file("whole.rs", &generate_snapshot_file(&schema("whole", &[])));
    assert_eq!(parse_create_file(&whole).unwrap().table_name, "whole");
}

#[test]
fn an_enum_snapshot_file_says_what_is_wrong_with_it() {
    let syntax = syn::parse_str::<syn::File>("fn broken( {").unwrap_err();
    assert_eq!(
        parse_enum_snapshot("fn broken( {").unwrap_err().to_string(),
        tf(key::PARSE_ERROR, &[&syntax])
    );

    let name_only = r#"fn up() { create_type().as_enum(Alias::new("genre")); }"#;
    let values_only = r#"fn up() { create_type().values([Alias::new("Roman")]); }"#;
    for source in ["fn main() {}", name_only, values_only] {
        assert_eq!(
            parse_enum_snapshot(source).unwrap_err().to_string(),
            t(key::CANNOT_EXTRACT_ENUM_TYPE),
            "{source}"
        );
    }

    let whole = parse_enum_snapshot(&generate_enum_snapshot_file(&ParsedEnum {
        name: "genre".to_string(),
        values: vec!["Roman".to_string(), "Policier".to_string()],
        places: Vec::new(),
        changes: Vec::new(),
    }))
    .unwrap();
    assert_eq!((whole.name.as_str(), whole.values.len()), ("genre", 2));
}

// ── Table names declared twice, or renamed twice ─────────────────────────────

const SHOP_ONLY: &str =
    r#"model! { Shop, table: "shop", pk: id => i32, { name: text [required], } }"#;
const BAKERY_ONLY: &str = r#"model! { Bakery, table: "bakery", changed_from: "shop", pk: id => i32, { name: text [required], } }"#;
const PASTRY_ONLY: &str = r#"model! { Pastry, table: "pastry", changed_from: "shop", pk: id => i32, { name: text [required], } }"#;

// Two models claiming the table of one: refused with the three names, with
// `--force` too, and nothing written. One of them alone is a plain rename.
fn two_tables_changed_from_the_same_one_are_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/shop.rs"), SHOP_ONLY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::remove_file(format!("{entities}/shop.rs")).unwrap();
    fs::write(format!("{entities}/bakery.rs"), BAKERY_ONLY).unwrap();
    fs::write(format!("{entities}/pastry.rs"), PASTRY_ONLY).unwrap();
    let before = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine).unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(key::RENAMED_TWICE, &["shop", "bakery", "pastry"]),
            "force: {force}"
        );
        assert_eq!(
            Refusal::about_of(&error),
            [
                About::Table("bakery".to_string()),
                About::Table("pastry".to_string())
            ]
        );
        assert_eq!(everything(&dir), before, "force: {force}");
    }

    fs::remove_file(format!("{entities}/pastry.rs")).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 2);
}
on_every_engine!(two_tables_changed_from_the_same_one_are_refused);

const BOSS: &str = r#"model! { Boss, table: "boss", pk: id => i32, { name: text [required], } }"#;
const BAKERY_WITH_BOSS: &str = r#"model! { Bakery, table: "bakery", changed_from: "shop", pk: id => i32, { name: text [required], boss_id: int [nullable] },
    relations: { belongs_to: boss via boss_id [set_null] } }"#;

// A renamed table that gets, in the same run, a key to a table of that run:
// its rename first, the target, then the key.
fn a_renamed_table_takes_a_key_to_a_table_of_the_same_run(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/shop.rs"), SHOP_ONLY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::remove_file(format!("{entities}/shop.rs")).unwrap();
    fs::write(format!("{entities}/bakery.rs"), BAKERY_WITH_BOSS).unwrap();
    fs::write(format!("{entities}/boss.rs"), BOSS).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    let lib = fs::read_to_string(format!("{path}/lib.rs")).unwrap();
    let place = |name: &str| lib.find(name).unwrap_or_else(|| panic!("no {name}: {lib}"));
    assert!(place("_rename_bakery_table") < place("_create_boss_table"));
    assert!(place("_create_boss_table") < place("_alter_bakery_table"));
}
on_every_engine!(a_renamed_table_takes_a_key_to_a_table_of_the_same_run);

// Two columns of a model that both come from one: one of them would get the
// rows of the column, the other none.
fn two_columns_changed_from_the_same_one_are_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/shop.rs"), SHOP_ONLY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(
        format!("{entities}/shop.rs"),
        SHOP_ONLY.replace(
            "name: text [required],",
            r#"title: text [required, changed_from: "name"], label: text [required, changed_from: "name"],"#,
        ),
    )
    .unwrap();
    let before = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine).unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(
                key::COLUMN_RENAMED_TWICE,
                &["shop", "name", "title", "label"]
            ),
            "force: {force}"
        );
        assert_eq!(
            Refusal::about_of(&error),
            [About::Table("shop".to_string())]
        );
        assert_eq!(everything(&dir), before, "force: {force}");
    }
}
on_every_engine!(two_columns_changed_from_the_same_one_are_refused);

// MySQL has no index for a whole long text: a model that asks for one is
// refused when the migration is written, created or changed. The other
// engines have one.
fn an_index_the_engine_does_not_have_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    let notes = |asked: &str| {
        format!(
            r#"model! {{ Note, table: "notes", pk: id => i32, {{ body: textarea [required{asked}], }} }}"#
        )
    };
    let file = format!("{entities}/note.rs");

    for applied_before in [false, true] {
        fs::write(&file, notes(", unique")).unwrap();
        if let DatabaseEngine::MySQL = engine.engine {
            let before = everything(&dir);
            let error = run_on(&entities, &path, true, engine).unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(key::COLUMN_NOT_INDEXED, &["body", "notes", "Text", "MySQL"])
            );
            assert_eq!(everything(&dir), before);
        } else {
            run_on(&entities, &path, true, engine).unwrap();
        }
        if !applied_before {
            fs::write(&file, notes("")).unwrap();
            if generated(&path).is_empty() {
                run_on(&entities, &path, true, engine).unwrap();
            }
            applied(&entities, &path, engine);
        }
    }
}
on_every_engine!(an_index_the_engine_does_not_have_is_refused);

// Only PostgreSQL has arrays: the other engines refuse the model when the
// migration is written.
fn an_array_is_refused_outside_postgres(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(
        format!("{entities}/note.rs"),
        r#"model! { Note, table: "notes", pk: id => i32, { tags: array(text) [nullable, default: []] } }"#,
    )
    .unwrap();
    let before = everything(&dir);
    let done = run_on(&entities, &path, true, engine);
    if let DatabaseEngine::PostgreSQL = engine.engine {
        done.unwrap();
        assert!(!generated(&path).is_empty());
        return;
    }
    assert_eq!(
        done.unwrap_err().to_string(),
        tf(
            key::COLUMN_POSTGRES_ONLY,
            &["tags", "notes", "TextArray", engine.engine.name()]
        )
    );
    assert_eq!(everything(&dir), before);
}
on_every_engine!(an_array_is_refused_outside_postgres);

// ── Names too long for the database ──────────────────────────────────────────

/// A model whose key to `owner` is named `{table}_owner_id_owner_fkey`.
fn child_of_owner(table: &str) -> String {
    format!(
        r#"model! {{ Child, table: "{table}", pk: id => i32, {{ owner_id: int [nullable] }},
    relations: {{ belongs_to: owner via owner_id [set_null] }} }}"#
    )
}

/// A model whose index is named `idx_{table}_city`.
fn indexed(table: &str) -> String {
    format!(
        r#"model! {{ Shelf, table: "{table}", pk: id => i32, {{ city: text [required] }},
    meta: {{ indexes: [(city)] }} }}"#
    )
}

// 63 characters pass, 64 don't, whichever engine the project runs on, and
// `--force` doesn't lift it: nothing is written.
fn a_name_of_64_characters_is_refused_and_one_of_63_is_not(engine: &TestEngine) {
    let key_table = |len: usize| "t".repeat(len - "_owner_id_owner_fkey".len());
    let index_table = |len: usize| "t".repeat(len - "idx__city".len());
    // A table, and the entity files that declare it, as (name, source).
    type Declared = (String, Vec<(String, String)>);
    let cases: [(&str, &dyn Fn(usize) -> Declared); 2] = [
        ("key", &|len| {
            let table = key_table(len);
            (
                table.clone(),
                vec![
                    ("owner.rs".into(), OWNER.into()),
                    ("child.rs".into(), child_of_owner(&table)),
                ],
            )
        }),
        ("index", &|len| {
            let table = index_table(len);
            (table.clone(), vec![("shelf.rs".into(), indexed(&table))])
        }),
    ];

    for (what, build) in cases {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        let (_, refused) = build(64);
        for (name, source) in &refused {
            fs::write(format!("{entities}/{name}"), source).unwrap();
        }
        // The empty `snapshots` folder is made before any check: files only.
        let before = everything(&dir);

        for force in [false, true] {
            let error = run_on(&entities, &path, force, engine).unwrap_err();
            assert_eq!(
                error.to_string(),
                t(key::LONG_IDENTIFIER_RENAME_REQUIRED),
                "{what}, force: {force}"
            );
            assert_eq!(everything(&dir), before, "{what}, force: {force}");
        }

        let (_, accepted) = build(63);
        for (name, source) in &accepted {
            fs::write(format!("{entities}/{name}"), source).unwrap();
        }
        run_on(&entities, &path, false, engine).unwrap();
        assert_eq!(generated(&path).len(), accepted.len(), "{what}");
    }
}
on_every_engine!(a_name_of_64_characters_is_refused_and_one_of_63_is_not);

// The lines told for each name that is added: the name, its length, the limit,
// and what to shorten. A key or an index that is dropped is never refused for
// its name.
#[test]
fn the_names_too_long_are_listed_with_their_length() {
    let tail = "_owner_id_owner_fkey";
    let at_limit = "t".repeat(63 - tail.len());
    let over = "t".repeat(64 - tail.len());
    use crate::migration::builder_data::create::validate::name_too_long::long_names;
    let owner_key = |table: &str| schema(table, &["owner"]).foreign_keys.remove(0);
    let key_created = |table: &str| {
        Create::Key(CreateKey {
            table: table.to_string(),
            key: owner_key(table),
        })
    };
    assert!(long_names([key_created(&at_limit)].iter()).is_empty());
    let name = format!("{over}{tail}");
    assert_eq!(
        long_names([key_created(&over)].iter()),
        [tf(
            key::KEY_NAME_TOO_LONG,
            &[name.as_str(), "64", "63", "owner_id"]
        )]
    );
    // The variant `delete` has no such validation.
    let key_dropped = DeleteFound(vec![Delete::Key(DeleteKey {
        table: over.clone(),
        key: owner_key(&over),
        named_for: over.clone(),
        target_at_run: "owner".to_string(),
    })]);
    assert_eq!(
        key_dropped.treat().validate().unwrap().apply().keys().len(),
        1
    );

    let index_created = |name: &str| {
        Create::Index(CreateIndex {
            table: "t".to_string(),
            index: named_index(name, &["city"], false),
        })
    };
    let (short, long) = ("i".repeat(63), "i".repeat(64));
    assert!(long_names([index_created(&short)].iter()).is_empty());
    assert_eq!(
        long_names([index_created(&long)].iter()),
        [tf(key::INDEX_NAME_TOO_LONG, &[long.as_str(), "64", "63"])]
    );
    let index_dropped = DeleteFound(vec![Delete::Index(DeleteIndex {
        table: "t".to_string(),
        index: named_index(&long, &["city"], false),
    })]);
    assert_eq!(
        index_dropped
            .treat()
            .validate()
            .unwrap()
            .apply()
            .indexes()
            .len(),
        1
    );

    // Every couple is looked at, and the keys of a table that is created
    // come before its indexes.
    let both = Create::Table(CreateTable {
        table: ParsedSchema {
            indexes: vec![named_index(&long, &["city"], false)],
            ..schema(&over, &["owner"])
        },
    });
    let lines = long_names([key_created(&at_limit), both, index_created(&long)].iter());
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[0].contains(&over), "{lines:?}");
    assert!(lines[1].contains(&long), "{lines:?}");
}

// ── The destructive changes: one line each, refused until `--force` ──────────

/// A destructive change: the models before and after (file name, source), the
/// table it happens to, and the line it is reported by.
struct Case {
    what: &'static str,
    before: Vec<(&'static str, String)>,
    after: Vec<(&'static str, String)>,
    table: &'static str,
    line: String,
}

fn item(body: &str) -> String {
    format!(r#"model! {{ Item, table: "items", pk: id => i32, {body} }}"#)
}

fn destructive_cases() -> Vec<Case> {
    let alone = |body: &str| vec![("item.rs", item(body))];
    let with_categories = |menu: &str| {
        vec![
            ("categorie.rs", CATEGORIES.to_string()),
            ("menu.rs", menu.to_string()),
        ]
    };
    let kind = "enums: { Kind: [A, B] }, { kind: choice [enum(Kind), required] }";
    let default_length = t(runique_i18n::keys::cli::makemigrations::label::DEFAULT_LENGTH);
    vec![
        Case {
            what: "a dropped column",
            before: alone("{ name: text [required], note: text [nullable] }"),
            after: alone("{ name: text [required] }"),
            table: "items",
            line: tf(key::DESTRUCTIVE_DROP_COLUMN, &["items", "note"]),
        },
        Case {
            what: "a changed type",
            before: alone("{ qty: text [required] }"),
            after: alone("{ qty: int [required] }"),
            table: "items",
            line: tf(
                key::DESTRUCTIVE_CHANGE_TYPE,
                &["items", "qty", "String", "Integer"],
            ),
        },
        Case {
            what: "a column leaving its enum",
            before: alone(kind),
            after: alone("{ kind: text [required] }"),
            table: "items",
            line: tf(key::DESTRUCTIVE_LEAVE_ENUM, &["items", "kind", "String"]),
        },
        Case {
            what: "a column entering an enum",
            before: alone("{ kind: text [required] }"),
            after: alone(kind),
            table: "items",
            line: tf(key::DESTRUCTIVE_ENTER_ENUM, &["items", "kind", "String"]),
        },
        Case {
            what: "a column made required",
            before: alone("{ name: text [required], note: text [nullable] }"),
            after: alone("{ name: text [required], note: text [required] }"),
            table: "items",
            line: tf(key::DESTRUCTIVE_MAKE_REQUIRED, &["items", "note"]),
        },
        Case {
            what: "a required column added without a default",
            before: alone("{ name: text [required] }"),
            after: alone("{ name: text [required], pages: int [required] }"),
            table: "items",
            line: tf(key::DESTRUCTIVE_ADD_REQUIRED, &["items", "pages"]),
        },
        Case {
            what: "a length narrowed",
            before: alone("{ name: text [required, max_length: 100] }"),
            after: alone("{ name: text [required, max_length: 50] }"),
            table: "items",
            line: tf(
                key::DESTRUCTIVE_NARROW_LENGTH,
                &["items", "name", "100", "50"],
            ),
        },
        Case {
            what: "a default length given a limit",
            before: alone("{ name: text [required] }"),
            after: alone("{ name: text [required, max_length: 50] }"),
            table: "items",
            line: tf(
                key::DESTRUCTIVE_NARROW_LENGTH,
                &["items", "name", default_length.as_ref(), "50"],
            ),
        },
        Case {
            what: "a decimal narrowed",
            before: alone("{ price: decimal [required, max_digits: 10, decimal_places: 2] }"),
            after: alone("{ price: decimal [required, max_digits: 10, decimal_places: 1] }"),
            table: "items",
            line: tf(
                key::DESTRUCTIVE_NARROW_DECIMAL,
                &["items", "price", "(10, 2)", "(10, 1)"],
            ),
        },
        Case {
            what: "a dropped key",
            before: with_categories(MENUS_IN_CATEGORY),
            after: with_categories(MENUS_ALONE),
            table: "menus",
            line: tf(
                key::DESTRUCTIVE_DROP_KEY,
                &["menus", "categorie_id", "categories"],
            ),
        },
        Case {
            what: "a cascade key added",
            before: with_categories(MENUS_ALONE),
            after: with_categories(&MENUS_IN_CATEGORY.replace("[set_null]", "[cascade]")),
            table: "menus",
            line: tf(
                key::DESTRUCTIVE_ADD_CASCADE_KEY,
                &["menus", "categorie_id", "categories"],
            ),
        },
    ]
}

// A missing length or precision is shown as the default one, on either side.
#[test]
fn a_narrowing_with_no_limit_names_the_default() {
    use crate::migration::DestructiveItem;
    let default = t(runique_i18n::keys::cli::makemigrations::label::DEFAULT_LENGTH);
    let line = |item: DestructiveItem| item.to_string();
    assert_eq!(
        line(DestructiveItem::NarrowLength {
            table: "items".into(),
            column: "name".into(),
            from: Some(300),
            to: None,
        }),
        tf(
            key::DESTRUCTIVE_NARROW_LENGTH,
            &["items", "name", "300", default.as_ref()]
        )
    );
    assert_eq!(
        line(DestructiveItem::NarrowDecimal {
            table: "items".into(),
            column: "price".into(),
            from: None,
            to: Some((10, 2)),
        }),
        tf(
            key::DESTRUCTIVE_NARROW_DECIMAL,
            &["items", "price", default.as_ref(), "(10, 2)"]
        )
    );
    assert_eq!(
        line(DestructiveItem::NarrowDecimal {
            table: "items".into(),
            column: "price".into(),
            from: Some((10, 2)),
            to: None,
        }),
        tf(
            key::DESTRUCTIVE_NARROW_DECIMAL,
            &["items", "price", "(10, 2)", default.as_ref()]
        )
    );
}

fn schemas_of(models: &[(&str, String)]) -> Vec<ParsedSchema> {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    for (name, source) in models {
        fs::write(format!("{entities}/{name}"), source).unwrap();
    }
    scan_models(&entities).unwrap().schemas
}

// Each case is reported by its own line, and by it alone: no other kind of
// line comes with it.
#[test]
fn each_destructive_change_is_reported_by_its_own_line() {
    for case in destructive_cases() {
        let find = |schemas: Vec<ParsedSchema>| {
            schemas
                .into_iter()
                .find(|s| s.table_name == case.table)
                .unwrap_or_else(|| panic!("{}: no `{}`", case.what, case.table))
        };
        let (before, after) = (
            find(schemas_of(&case.before)),
            find(schemas_of(&case.after)),
        );
        assert_eq!(
            crate::migration::tests::destructive_lines(&compare(&before, &after)),
            [case.line],
            "{}",
            case.what
        );
    }

    // A table dropped, found by its name alone.
    assert_eq!(
        crate::migration::DestructiveItem::DropTable {
            table: "items".into()
        }
        .to_string(),
        tf(key::DESTRUCTIVE_DROP_TABLE, &["items"])
    );
}

// The whole command, on every engine: without `--force` the run is refused
// with the same message whatever the change, and the project is as it was; with
// it, the migration is written.
fn every_destructive_change_is_refused_without_force_and_written_with_it(engine: &TestEngine) {
    for case in destructive_cases() {
        nothing_applied(engine);
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        for (name, source) in &case.before {
            fs::write(format!("{entities}/{name}"), source).unwrap();
        }
        run_on(&entities, &path, false, engine).unwrap();
        applied(&entities, &path, engine);
        for (name, source) in &case.after {
            fs::write(format!("{entities}/{name}"), source).unwrap();
        }
        let before = everything(&dir);
        let modules = lib_modules(&path).unwrap().len();

        let error = run_on(&entities, &path, false, engine).unwrap_err();
        assert_eq!(
            error.to_string(),
            t(key::DESTRUCTIVE_REQUIRE_FORCE),
            "{}",
            case.what
        );
        assert_eq!(everything(&dir), before, "{}", case.what);

        run_on(&entities, &path, true, engine).unwrap();
        assert!(
            lib_modules(&path).unwrap().len() > modules,
            "{}: nothing written with --force",
            case.what
        );
    }
}
on_every_engine!(every_destructive_change_is_refused_without_force_and_written_with_it);

// A change that is not destructive is never refused: the pendant of the above.
fn a_harmless_change_needs_no_force(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(generated(&path).len(), 2);
}
on_every_engine!(a_harmless_change_needs_no_force);

// ── A value taken out of an enum, at the guard itself ────────────────────────

fn enum_table(table: &str, column: &str, of: &str, values: &[&str]) -> ParsedSchema {
    ParsedSchema {
        table_name: table.into(),
        columns: vec![ParsedColumn {
            name: column.into(),
            enum_name: Some(of.into()),
            enum_string_values: values.iter().map(|value| value.to_string()).collect(),
            ..ParsedColumn::default()
        }],
        ..ParsedSchema::default()
    }
}

fn value_out(enum_name: &str, value: &str, change_to: Option<&str>) -> Delete {
    Delete::EnumValue(DeleteEnumValue {
        enum_name: enum_name.into(),
        value: value.into(),
        change_to: change_to.map(str::to_string),
        places: Vec::new(),
    })
}

fn guard(
    models: Vec<ParsedSchema>,
    extensions: Vec<ParsedSchema>,
    removed: Vec<Delete>,
) -> anyhow::Result<()> {
    use crate::migration::{
        builder_data::read::ReadState,
        utils::treat::destructive::validate::enum_value_without_change,
    };
    let state = ReadState {
        models,
        extensions,
        ..ReadState::default()
    };
    enum_value_without_change(&state, &deleted_of(removed))
}

// A value that leaves, with no replacement, is refused when a column of a
// model or of an `extend!{}` block uses its enum, whatever the casing of the
// name the column gives it; every such column is named, models first.
#[test]
fn a_removed_value_is_refused_when_a_column_uses_its_enum() {
    let error = guard(
        vec![enum_table("books", "genre", "Genre", &["Roman"])],
        vec![enum_table("eihwaz_users", "style", "Genre", &["Roman"])],
        vec![value_out("genre", "Poesie", None)],
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        tf(
            key::ENUM_VALUE_WITHOUT_CHANGE,
            &[
                "Poesie",
                "genre",
                "books.genre, eihwaz_users.style",
                "Poesie"
            ]
        )
    );
    assert_eq!(Refusal::about_of(&error), [About::Enum("genre".into())]);
}

// The other side: a value that goes with a replacement, a value of an enum no
// column uses, a column that is no enum column, and a couple that is not a
// value, pass. An unused value never hides a used one that comes after it.
#[test]
fn a_removed_value_passes_when_it_is_merged_or_no_column_uses_it() {
    let books = || vec![enum_table("books", "genre", "Genre", &["Roman"])];

    guard(
        books(),
        vec![],
        vec![value_out("genre", "Poesie", Some("Roman"))],
    )
    .unwrap();
    guard(books(), vec![], vec![value_out("mood", "Calm", None)]).unwrap();
    guard(vec![], vec![], vec![value_out("genre", "Poesie", None)]).unwrap();

    let no_enum = ParsedSchema {
        table_name: "books".into(),
        columns: vec![ParsedColumn {
            name: "genre".into(),
            ..ParsedColumn::default()
        }],
        ..ParsedSchema::default()
    };
    guard(
        vec![no_enum],
        vec![],
        vec![value_out("genre", "Poesie", None)],
    )
    .unwrap();

    let ignored = ParsedSchema {
        columns: vec![ParsedColumn {
            ignored: true,
            ..enum_table("books", "genre", "Genre", &["Roman"])
                .columns
                .remove(0)
        }],
        ..enum_table("books", "genre", "Genre", &["Roman"])
    };
    guard(
        vec![ignored],
        vec![],
        vec![value_out("genre", "Poesie", None)],
    )
    .unwrap();

    guard(
        books(),
        vec![],
        vec![Delete::Column(DeleteColumn {
            table: "books".into(),
            column: ParsedColumn::default(),
        })],
    )
    .unwrap();

    let error = guard(
        books(),
        vec![],
        vec![
            value_out("mood", "Calm", None),
            value_out("genre", "Poesie", None),
        ],
    )
    .unwrap_err();
    assert!(error.to_string().contains("Poesie"), "{error}");
    guard(
        books(),
        vec![],
        vec![
            value_out("genre", "Poesie", Some("Roman")),
            value_out("genre", "Essai", Some("Roman")),
        ],
    )
    .unwrap();
}
