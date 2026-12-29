//! Run again before anything is applied: the waiting migrations are replaced.
use std::{fs, path::Path};

use super::{
    super::*,
    paused_tables::USERS_PAUSED,
    renamed_tables::up_and_down,
    test_engines::{TestEngine, nothing_applied, record_in_database, run_on},
    written_batch::migrations_src,
};
use crate::{atomic::tests::TempDir, migration::builder_data::read::collect_data::snapshots::*};

pub(super) const USERS: &str = r#"model! { User, table: "users", pk: id => i32, { username: text [required], email: text [required], } }"#;
pub(super) const USERS_BIO: &str = r#"model! { User, table: "users", pk: id => i32, { username: text [required], email: text [required], bio: text [nullable], } }"#;
pub(super) const USERS_NO_EMAIL: &str = r#"model! { User, table: "users", pk: id => i32, { username: text [required], bio: text [nullable], } }"#;
pub(super) const POSTS: &str =
    r#"model! { Post, table: "posts", pk: id => i32, { title: text [required], } }"#;

/// A project: its entities folder and its `migration/src`, both empty.
pub(super) fn project(dir: &TempDir) -> (String, String) {
    let entities = dir.join("entities");
    fs::create_dir(&entities).unwrap();
    let migrations = migrations_src(dir, None);
    (entities.to_str().unwrap().to_string(), migrations)
}

/// The generated migrations under `path`: file name, content.
pub(super) fn generated(path: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = fs::read_dir(path)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|file| {
            let name = file.file_name().unwrap().to_string_lossy().to_string();
            name.starts_with('m') && name.ends_with("_table.rs")
        })
        .map(|file| {
            (
                file.file_name().unwrap().to_string_lossy().to_string(),
                fs::read_to_string(&file).unwrap(),
            )
        })
        .collect();
    found.sort();
    found
}

/// Every file of `dir`, with its content: what a refusal must leave as it is.
pub(super) fn everything(dir: &TempDir) -> Vec<(String, String)> {
    dir.entries()
        .into_iter()
        .filter(|entry| dir.join(entry).is_file())
        .map(|entry| {
            let content = fs::read_to_string(dir.join(&entry)).unwrap();
            (entry, content)
        })
        .collect()
}

/// A run that changes destructive elements, without `--force`.
pub(super) fn assert_needs_force(error: &anyhow::Error) {
    assert_eq!(
        error.to_string(),
        t(runique_i18n::keys::cli::makemigrations::error::DESTRUCTIVE_REQUIRE_FORCE)
    );
}

/// A run the power cut short, that a developer's edit stops the repair of.
pub(super) fn assert_interrupted(error: &anyhow::Error, migrations_path: &str) {
    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::recover::error::INTERRUPTED_RUN,
            &[migrations_path]
        )
    );
}

/// What `migration up` does once the database took the migrations.
pub(super) fn applied(entities: &str, path: &str, engine: &TestEngine) {
    record_in_database(path, engine);
    crate::migration::up::apply::record_applied(entities, path, &marked(path)).unwrap();
}

// The folder of the errors tells the last run only: a run that was refused
// nothing empties it, whether it writes migrations or finds nothing to
// migrate.
fn a_run_without_error_empties_the_folder_of_the_errors(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    let errors = Path::new(&path).join("errors").join("makemigrations");
    let left = |names: &[&str]| {
        fs::create_dir_all(&errors).unwrap();
        for name in names {
            fs::write(errors.join(name), "// runique: before\n").unwrap();
        }
    };
    let count = || fs::read_dir(&errors).unwrap().count();

    left(&["users.rs", "genre.rs"]);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);
    assert_eq!(count(), 0);

    applied(&entities, &path, engine);
    left(&["users.rs"]);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);
    assert_eq!(count(), 0);
}
on_every_engine!(a_run_without_error_empties_the_folder_of_the_errors);

// A migration that was applied is never written again. Two changes of one
// table in the same second, the first one applied in between, would give
// both files the same name: the second run takes the next second, and
// starts from the first.
fn an_applied_migration_is_never_written_again(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let before = lib_modules(&path).unwrap();
    let first = before.last().unwrap().clone();
    assert!(first.ends_with("_alter_users_table"), "{first}");
    let first_content = fs::read_to_string(format!("{path}/{first}.rs")).unwrap();

    fs::write(
        format!("{entities}/user.rs"),
        USERS_BIO.replace(
            "bio: text [nullable],",
            "bio: text [nullable], age: int [nullable],",
        ),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let after = lib_modules(&path).unwrap();
    assert_eq!(after.len(), before.len() + 1, "{after:?}");
    let second = after.last().unwrap();
    assert!(second.ends_with("_alter_users_table"), "{second}");
    assert_ne!(second, &first);
    assert_eq!(
        fs::read_to_string(format!("{path}/{first}.rs")).unwrap(),
        first_content
    );
    let second_content = fs::read_to_string(format!("{path}/{second}.rs")).unwrap();
    assert_eq!(started_from(&second_content), Some(first.as_str()));
    assert!(second_content.contains("age"), "{second_content}");
}
on_every_engine!(an_applied_migration_is_never_written_again);

// The command writes the migration and registers it; the snapshot waits for
// `migration up`.
fn a_run_writes_no_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(files[0].0.ends_with("_create_users_table.rs"));
    assert!(has_marker(&files[0].1, WAIT_MIGRATION));
    assert!(!Path::new(&snapshot_file_path(&path, "users")).exists());

    applied(&entities, &path, engine);
    assert!(Path::new(&snapshot_file_path(&path, "users")).exists());
}
on_every_engine!(a_run_writes_no_snapshot);

/// The migrations of `path` no `migration up` finished: the modules of
/// `lib.rs` whose file still carries the mark, in its order.
pub(super) fn marked(path: &str) -> Vec<String> {
    lib_modules(path)
        .unwrap()
        .into_iter()
        .filter(|module| {
            fs::read_to_string(format!("{path}/{module}.rs"))
                .is_ok_and(|content| has_marker(&content, WAIT_MIGRATION))
        })
        .collect()
}

/// A run stopped on the migrations not applied on this database or not
/// finished: `waiting`, the modules of `lib.rs` it names, in its order.
fn assert_waiting(error: &anyhow::Error, waiting: &[String]) {
    assert!(!waiting.is_empty());
    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::MIGRATIONS_WAITING,
            &[waiting.join("\n  ")]
        )
    );
}

// Nothing changed since the last run: not a file is rewritten, whatever the
// second of the new run.
fn a_run_again_without_a_change_rewrites_nothing(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let before = everything(&dir);

    std::thread::sleep(std::time::Duration::from_secs(1));
    for force in [false, true] {
        run_on(&entities, &path, force, engine).unwrap();
        assert_eq!(everything(&dir), before, "force: {force}");
    }
}
on_every_engine!(a_run_again_without_a_change_rewrites_nothing);

// The model changed before the creation was applied: the creation is written
// again, whole, under one name in `lib.rs`. Once applied, nothing is left to
// migrate.
fn a_change_before_applying_replaces_the_waiting_creation(engine: &TestEngine) {
    for same_second in [true, false] {
        nothing_applied(engine);
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(format!("{entities}/user.rs"), USERS).unwrap();
        run_on(&entities, &path, false, engine).unwrap();
        if !same_second {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }

        fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
        run_on(&entities, &path, false, engine).unwrap();

        let files = generated(&path);
        assert_eq!(files.len(), 1, "{files:?}");
        assert!(files[0].0.ends_with("_create_users_table.rs"), "{files:?}");
        assert!(files[0].1.contains("bio"), "{}", files[0].1);
        assert_eq!(started_from(&files[0].1), Some("none"));
        assert_eq!(
            lib_modules(&path).unwrap(),
            [files[0].0.trim_end_matches(".rs")]
        );

        applied(&entities, &path, engine);
        let settled = everything(&dir);
        run_on(&entities, &path, false, engine).unwrap();
        assert_eq!(everything(&dir), settled);
    }
}
on_every_engine!(a_change_before_applying_replaces_the_waiting_creation);

// The model the waiting creation was for left the project, or is paused, and
// another one came: the creation leaves with its line in `lib.rs`.
fn a_waiting_migration_of_a_model_that_left_is_removed(engine: &TestEngine) {
    for user in ["", USERS_PAUSED] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(format!("{entities}/user.rs"), USERS).unwrap();
        run_on(&entities, &path, false, engine).unwrap();

        fs::write(format!("{entities}/user.rs"), user).unwrap();
        fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
        run_on(&entities, &path, false, engine).unwrap();

        let files = generated(&path);
        assert_eq!(files.len(), 1, "{files:?}");
        assert!(files[0].0.ends_with("_create_posts_table.rs"), "{files:?}");
        assert_eq!(
            lib_modules(&path).unwrap(),
            [files[0].0.trim_end_matches(".rs")]
        );
        assert!(!crate::atomic::interrupted(Path::new(&path)));
    }
}
on_every_engine!(a_waiting_migration_of_a_model_that_left_is_removed);

// The change is taken back before it was applied: its migration leaves, and
// the project is as it was before the change.
fn a_change_undone_removes_the_waiting_migration(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let before = everything(&dir);

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 2);

    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_change_undone_removes_the_waiting_migration);

// Two changes in a row after an applied creation: one alteration, from the
// applied state to the model, and it starts from the creation.
fn a_waiting_alteration_is_replaced_and_the_applied_creation_stays(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let create = generated(&path).remove(0);

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    fs::write(format!("{entities}/user.rs"), USERS_NO_EMAIL).unwrap();
    run_on(&entities, &path, true, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 2, "{files:?}");
    assert!(files.contains(&create), "{files:?}");
    let alter = files.iter().find(|file| **file != create).unwrap();
    assert!(alter.0.ends_with("_alter_users_table.rs"), "{files:?}");
    let (up, _) = up_and_down(&alter.1);
    assert!(up.contains("bio") && up.contains("drop_column"), "{up}");
    assert_eq!(
        started_from(&alter.1),
        Some(create.0.trim_end_matches(".rs"))
    );
}
on_every_engine!(a_waiting_alteration_is_replaced_and_the_applied_creation_stays);

// A run that is refused writes nothing: the migration of the run before stays
// as it was.
fn a_refused_run_leaves_the_waiting_migration_as_it_was(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let before = (generated(&path), lib_modules(&path).unwrap());

    fs::write(format!("{entities}/user.rs"), USERS_NO_EMAIL).unwrap();
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    assert_eq!((generated(&path), lib_modules(&path).unwrap()), before);
}
on_every_engine!(a_refused_run_leaves_the_waiting_migration_as_it_was);

// The two statuses that stop a run. A migration applied on another database:
// its mark is gone, and this database doesn't record it. A migration this
// database applied whose files are not finished: recorded, still marked.
// Each stops the run, and the run goes on once the migration is both.
fn a_run_stops_on_a_migration_not_applied_here_or_not_finished(engine: &TestEngine) {
    for not_applied_here in [true, false] {
        nothing_applied(engine);
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(format!("{entities}/user.rs"), USERS).unwrap();
        run_on(&entities, &path, false, engine).unwrap();
        let modules = lib_modules(&path).unwrap();
        let finish = || {
            crate::migration::up::apply::record_applied(&entities, &path, &marked(&path)).unwrap()
        };
        match not_applied_here {
            true => drop(finish()),
            false => record_in_database(&path, engine),
        }
        let before = everything(&dir);

        for force in [false, true] {
            let error = run_on(&entities, &path, force, engine).unwrap_err();
            assert_waiting(&error, &modules);
            assert_eq!(
                everything(&dir),
                before,
                "not applied here: {not_applied_here}, force: {force}"
            );
        }

        match not_applied_here {
            true => record_in_database(&path, engine),
            false => drop(finish()),
        }
        run_on(&entities, &path, false, engine).unwrap();
        assert_eq!(generated(&path).len(), 1, "{not_applied_here}");
    }
}
on_every_engine!(a_run_stops_on_a_migration_not_applied_here_or_not_finished);

// Once applied, a migration is never written again: each change after it is
// an alteration of its own, next to the ones before.
fn an_applied_migration_is_never_replaced(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let create = generated(&path).remove(0);

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let first = generated(&path)
        .into_iter()
        .find(|(name, _)| name.ends_with("_alter_users_table.rs"))
        .unwrap();
    assert!(first.1.contains("bio"), "{}", first.1);

    fs::write(format!("{entities}/user.rs"), USERS_NO_EMAIL).unwrap();
    run_on(&entities, &path, true, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 3, "{files:?}");
    assert!(files.contains(&create), "{files:?}");
    assert!(files.contains(&first), "{files:?}");
    let second = files
        .iter()
        .find(|file| **file != create && **file != first)
        .unwrap();
    // From the applied state to the model: the second change alone.
    assert!(second.0.ends_with("_alter_users_table.rs"), "{files:?}");
    let (up, _) = up_and_down(&second.1);
    assert!(
        up.contains("drop_column") && !up.contains("add_column"),
        "{up}"
    );
    assert_eq!(
        started_from(&second.1),
        Some(first.0.trim_end_matches(".rs"))
    );
}
on_every_engine!(an_applied_migration_is_never_replaced);
