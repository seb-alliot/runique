//! Table names declared twice, or renamed twice.
use runique_i18n::keys::cli::makemigrations::error as key;

use super::super::*;
use crate::utils::{About, Refusal};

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
