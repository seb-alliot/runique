//! A primary key that changed since its snapshot.
use std::fs;

use super::{
    super::*,
    plan_helpers::schema,
    renamed_tables::{BAKERY, OWNER, shop_project},
    test_engines::{TestEngine, run_on, run_with},
    waiting_replaced::{
        POSTS, USERS, USERS_BIO, USERS_NO_EMAIL, applied, everything, generated, project,
    },
};
use crate::{atomic::tests::TempDir, migration::types::ParsedColumn};

fn keyed(table: &str, key: Option<(&str, &str)>) -> ParsedSchema {
    ParsedSchema {
        primary_key: key.map(|(name, col_type)| ParsedColumn {
            name: name.into(),
            col_type: crate::migration::ColumnType::from_name(col_type)
                .expect("the name of a column type"),
            ..ParsedColumn::default()
        }),
        ..schema(table, &[])
    }
}

// Name, type, or both: one line naming the table and both keys. The same
// key, or a side without one, says nothing.
#[test]
fn a_primary_key_is_compared_by_its_name_and_its_type() {
    let was = keyed("users", Some(("id", "Integer")));
    let change = |now: Option<(&str, &str)>| primary_key_change(&was, &keyed("users", now));

    assert_eq!(change(Some(("id", "Integer"))), None);
    assert_eq!(
        change(Some(("id", "Uuid"))).as_deref(),
        Some("  users: id (Integer) -> id (Uuid)")
    );
    assert_eq!(
        change(Some(("uid", "Integer"))).as_deref(),
        Some("  users: id (Integer) -> uid (Integer)")
    );
    assert_eq!(
        change(Some(("uid", "BigInteger"))).as_deref(),
        Some("  users: id (Integer) -> uid (BigInteger)")
    );
    assert_eq!(change(None), None, "a model without a key");
    assert_eq!(
        primary_key_change(&keyed("users", None), &was),
        None,
        "a snapshot without a key"
    );
}

// The line names the table as the model calls it now.
#[test]
fn a_changed_key_is_reported_under_the_name_of_the_model() {
    let was = keyed("shop", Some(("id", "Integer")));
    let now = keyed("bakery", Some(("id", "Uuid")));
    assert_eq!(
        primary_key_change(&was, &now).as_deref(),
        Some("  bakery: id (Integer) -> id (Uuid)")
    );
}

/// `users` applied with an `i32` key, then its model rewritten by `change`.
fn users_with_another_key(
    dir: &TempDir,
    change: (&str, &str),
    engine: &TestEngine,
) -> (String, String) {
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let model = USERS.replace(change.0, change.1);
    assert_ne!(model, USERS);
    fs::write(format!("{entities}/user.rs"), model).unwrap();
    (entities, path)
}

// The whole command: a key whose type changed is refused, `--force` or not,
// and nothing is written.
fn a_key_that_changed_type_is_refused_with_or_without_force(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = users_with_another_key(&dir, ("id => i32", "id => uuid"), engine);
    let before = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine)
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            tf(
                runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
                &["  users: id (Integer) -> id (Uuid)"]
            ),
            "force: {force}"
        );
        assert_eq!(everything(&dir), before, "force: {force}");
    }
}
on_every_engine!(a_key_that_changed_type_is_refused_with_or_without_force);

fn a_key_that_changed_name_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = users_with_another_key(&dir, ("id => i32", "uid => i32"), engine);
    let before = everything(&dir);

    let error = run_on(&entities, &path, true, engine)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("  users: id (Integer) -> uid (Integer)"),
        "{error}"
    );
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_key_that_changed_name_is_refused);

// The key put back as it was: the command runs again, and the other change
// of the model is migrated.
fn the_former_key_added_again_lets_the_command_run(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = users_with_another_key(&dir, ("id => i32", "id => i64"), engine);
    let error = run_on(&entities, &path, false, engine).unwrap_err();
    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
            &["  users: id (Integer) -> id (BigInteger)"]
        )
    );

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 2);
}
on_every_engine!(the_former_key_added_again_lets_the_command_run);

// Every table is named in one refusal, not one per run; a table whose key
// didn't move is not.
fn every_table_with_a_changed_key_is_named_at_once(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    fs::write(format!("{entities}/owner.rs"), OWNER).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(
        format!("{entities}/user.rs"),
        USERS.replace("id => i32", "id => i64"),
    )
    .unwrap();
    fs::write(
        format!("{entities}/post.rs"),
        POSTS.replace("id => i32", "id => uuid"),
    )
    .unwrap();
    let before = everything(&dir);

    let error = run_on(&entities, &path, true, engine)
        .unwrap_err()
        .to_string();

    assert!(
        error.contains("  users: id (Integer) -> id (BigInteger)"),
        "{error}"
    );
    assert!(
        error.contains("  posts: id (Integer) -> id (Uuid)"),
        "{error}"
    );
    assert!(!error.contains("owner"), "{error}");
    assert_eq!(everything(&dir), before);
}
on_every_engine!(every_table_with_a_changed_key_is_named_at_once);

// The refusal comes before the destructive guard: a column dropped in the
// same run is not what the dev is told about.
fn a_changed_key_is_refused_before_the_destructive_changes_are_listed(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let model = USERS_NO_EMAIL.replace("id => i32", "id => i64");
    fs::write(format!("{entities}/user.rs"), model).unwrap();

    let error = run_on(&entities, &path, false, engine)
        .unwrap_err()
        .to_string();

    assert!(
        error.contains("  users: id (Integer) -> id (BigInteger)"),
        "{error}"
    );
    assert!(!error.contains("DROP COLUMN"), "{error}");
}
on_every_engine!(a_changed_key_is_refused_before_the_destructive_changes_are_listed);

// A table renamed in the same run is compared to the snapshot of its former
// name, and named as the model calls it now.
fn a_renamed_table_keeps_the_key_of_its_former_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);
    fs::write(
        format!("{entities}/shop.rs"),
        BAKERY.replace("id => i32", "id => i64"),
    )
    .unwrap();
    let before = everything(&dir);

    let error = run_on(&entities, &path, false, engine)
        .unwrap_err()
        .to_string();

    assert!(
        error.contains("  bakery: id (Integer) -> id (BigInteger)"),
        "{error}"
    );
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_renamed_table_keeps_the_key_of_its_former_snapshot);

// `Pk` follows the project's feature: the day the project changes it, every
// key written `Pk` changes type, and the command says so instead of running.
fn a_project_changing_its_key_feature_is_refused(engine: &TestEngine) {
    use runique_dsl::{ast::PkType, with_project_pk};

    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    let model = USERS.replace("id => i32", "id => Pk");
    fs::write(format!("{entities}/user.rs"), model).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    // The snapshot is written from the model: read with the same feature.
    with_project_pk(PkType::I32, || applied(&entities, &path, engine));
    let settled = everything(&dir);

    // The same feature: nothing changed.
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), settled);

    for (feature, line) in [
        ("big-pk", "  users: id (Integer) -> id (BigInteger)"),
        ("pk-uuid", "  users: id (Integer) -> id (Uuid)"),
    ] {
        let error = run_with(&entities, &path, true, engine, &[feature])
            .unwrap_err()
            .to_string();
        assert!(error.contains(line), "{error}");
        assert_eq!(everything(&dir), settled);
    }
}
on_every_engine!(a_project_changing_its_key_feature_is_refused);
