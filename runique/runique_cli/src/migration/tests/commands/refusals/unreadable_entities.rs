//! The entities: what is read, and what can't be.
use runique_i18n::keys::cli::makemigrations::error as key;

use super::super::*;
use crate::utils::{About, Refusal};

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
