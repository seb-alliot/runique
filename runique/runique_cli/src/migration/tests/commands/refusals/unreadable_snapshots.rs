//! The snapshots: read the same way, whatever folder they are in.
use runique_i18n::keys::cli::makemigrations::error as key;

use super::super::*;
use crate::utils::{About, Refusal};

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
