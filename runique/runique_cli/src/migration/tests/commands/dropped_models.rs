//! A table Runique migrated and that no model produces any more.
use std::{fs, path::Path};

use super::{
    super::*,
    plan_helpers::{built, schema},
    test_engines::{TestEngine, run_on},
    waiting_replaced::{
        POSTS, USERS, USERS_BIO, applied, assert_needs_force, everything, generated, marked,
        project,
    },
};
use crate::{
    atomic::tests::TempDir,
    migration::{builder_data::read::collect_data::snapshots::*, data::table, utils::lib_file::*},
};

pub(super) const CATEGORIES: &str =
    r#"model! { Categorie, table: "categories", pk: id => i32, { nom: text [required], } }"#;
pub(super) const MENUS_IN_CATEGORY: &str = r#"model! { Menu, table: "menus", pk: id => i32, { titre: text [required], categorie_id: int [nullable] },
    relations: { belongs_to: categorie via categorie_id [set_null] } }"#;
// The same table once the relation is given up: the column stays, the key goes.
pub(super) const MENUS_ALONE: &str = r#"model! { Menu, table: "menus", pk: id => i32, { titre: text [required], categorie_id: int [nullable] } }"#;

/// The names of the generated migrations under `path`, in the order `lib.rs`
/// runs them.
pub(super) fn run_order(path: &str) -> Vec<String> {
    let lib = fs::read_to_string(lib_path(path)).unwrap();
    let mut modules: Vec<(usize, String)> = generated(path)
        .into_iter()
        .map(|(name, _)| name.trim_end_matches(".rs").to_string())
        .filter_map(|module| {
            lib.find(&format!("Box::new({module}::Migration)"))
                .map(|at| (at, module))
        })
        .collect();
    modules.sort();
    modules.into_iter().map(|(_, module)| module).collect()
}

pub(super) fn kind_of(module: &str) -> &str {
    // `m{date}_{time}_{kind}_{table}_table`
    module.splitn(3, '_').nth(2).unwrap_or_default()
}

// The snapshots of `snapshots/tables/` without a model are the tables to drop, by
// name; a table of the framework never is, and a table with a model neither.
#[test]
fn a_migrated_table_without_a_model_is_to_drop() {
    let snapshots = || {
        vec![
            schema("plats", &[]),
            schema("menus", &[]),
            schema("eihwaz_users", &[]),
            schema("eihwaz_custom", &[]),
            schema("categories", &[]),
        ]
    };
    let names = |dropped: Vec<DeleteTable>| -> Vec<String> {
        dropped.into_iter().map(|d| d.table.table_name).collect()
    };

    assert_eq!(
        names(table::delete::find(
            snapshots(),
            &[schema("menus", &[])],
            &[]
        )),
        ["categories", "plats"]
    );
    assert_eq!(
        names(table::delete::find(snapshots(), &[], &[])),
        ["categories", "menus", "plats"]
    );
    assert!(table::delete::find(vec![], &[schema("menus", &[])], &[]).is_empty());
}

// One line per table, the wording the guard shows: a dropped table reaches
// the guard under its name.
#[test]
fn a_dropped_table_is_announced_as_a_loss_of_data() {
    let dropped = |names: &[&str]| -> Vec<Delete> {
        names
            .iter()
            .map(|name| {
                Delete::Table(DeleteTable {
                    table: schema(name, &[]),
                })
            })
            .collect()
    };
    let lines = |names: &[&str]| {
        let diff = Diff {
            delete: DeleteAnswer(
                dropped(names)
                    .into_iter()
                    .map(|couple| (crate::migration::Order::DeleteTable, couple))
                    .collect(),
            ),
            ..Diff::default()
        };
        destructive_items(&diff.create, &diff.rename, &diff.update, &diff.delete)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        lines(&["menus", "plats"]),
        [
            "  menus: DROP TABLE (data loss)",
            "  plats: DROP TABLE (data loss)"
        ]
    );
    assert!(lines(&[]).is_empty());
}

// The table that references goes before the one it references, whatever
// their names; a table on its own keeps its place by name.
#[test]
fn tables_are_dropped_from_the_one_that_references() {
    let order = |tables: Vec<ParsedSchema>| -> Vec<String> {
        let tables: Vec<DeleteTable> = tables
            .into_iter()
            .map(|table| DeleteTable { table })
            .collect();
        let sorted = SortOrder {
            dropped: drop_order(tables),
            ..SortOrder::default()
        };
        built(&Diff::default(), &sorted, "m", &[])
            .lib_modules
            .iter()
            .map(|m| migration_target(m).unwrap().1.to_string())
            .collect()
    };

    assert_eq!(
        order(vec![
            schema("a_parent", &[]),
            schema("z_child", &["a_parent"])
        ]),
        ["z_child", "a_parent"]
    );
    assert_eq!(
        order(vec![
            schema("z_parent", &[]),
            schema("a_child", &["z_parent"])
        ]),
        ["a_child", "z_parent"]
    );
    // A chain: the furthest from the root first.
    assert_eq!(
        order(vec![
            schema("b", &["a"]),
            schema("a", &[]),
            schema("c", &["b"]),
        ]),
        ["c", "b", "a"]
    );
    // A key to a table that stays, or to itself, asks for no order.
    assert_eq!(
        order(vec![schema("b", &["kept"]), schema("a", &["a"])]),
        ["b", "a"]
    );
}

// The file that drops a table: `IF EXISTS` in `up`, the table created again
// in `down`, the tag and the starting point on top like any migration.
#[test]
fn a_drop_migration_is_the_creation_reversed() {
    let menus = schema("menus", &["categories"]);
    let sorted = SortOrder {
        dropped: vec![DeleteTable {
            table: menus.clone(),
        }],
        ..SortOrder::default()
    };
    let plan = built(
        &Diff::default(),
        &sorted,
        "m",
        &["m20250101_000000_create_menus_table".to_string()],
    );

    assert_eq!(plan.lib_modules, ["m20260101_000000_drop_menus_table"]);
    let (path, content) = &plan.files[0];
    assert_eq!(path, "m/m20260101_000000_drop_menus_table.rs");
    assert!(
        content.starts_with(&format!("{WAIT_MIGRATION}\n")),
        "{content}"
    );
    assert_eq!(
        started_from(content),
        Some("m20250101_000000_create_menus_table")
    );
    let (up, down) = content.split_once("async fn down").unwrap();
    assert!(up.contains(".drop_table(Table::drop()"), "{up}");
    assert!(up.contains(".if_exists()"), "{up}");
    assert!(!up.contains("create_table"), "{up}");
    assert!(down.contains("Table::create()"), "{down}");
    assert!(
        down.contains("menus_categories_id_categories_fkey"),
        "{down}"
    );
    assert!(!down.contains("drop_table"), "{down}");
    // The creation it mirrors drops without `IF EXISTS`, as before.
    assert!(!generate_create_file(&menus).contains(".if_exists()"));
}

// A cycle of keys between two dropped tables: no order works, so the key
// still pointing to the first table to go is removed before it, off SQLite.
#[test]
fn a_cycle_of_dropped_tables_loses_its_closing_key_first() {
    let sorted = SortOrder {
        dropped: drop_order(vec![
            DeleteTable {
                table: schema("a", &["b"]),
            },
            DeleteTable {
                table: schema("b", &["a"]),
            },
        ]),
        ..SortOrder::default()
    };
    let plan = built(&Diff::default(), &sorted, "m", &[]);

    // Created `a` then `b`: dropped `b` first, which `a` still points to.
    assert_eq!(
        plan.lib_modules,
        [
            "m20260101_000000_drop_b_table",
            "m20260101_000000_drop_a_table"
        ]
    );
    let (up_b, _) = plan.files[0].1.split_once("async fn down").unwrap();
    let key = up_b.find("a_b_id_b_fkey").expect("the closing key");
    let table = up_b.find(".drop_table(").expect("the drop");
    assert!(key < table, "{up_b}");
    assert!(up_b.contains("DbBackend::Sqlite"), "{up_b}");
    let (up_a, _) = plan.files[1].1.split_once("async fn down").unwrap();
    assert!(!up_a.contains("drop_foreign_key"), "{up_a}");
}

// The whole command: refused without `--force`, naming the table, and
// nothing is written, not even the harmless change of the same run.
fn a_table_to_drop_is_refused_without_force(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);

    fs::remove_file(format!("{entities}/post.rs")).unwrap();
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    let before = everything(&dir);

    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_table_to_drop_is_refused_without_force);

// With `--force`: the migration is written, the snapshot stays until the
// drop is applied, then goes. Running again in between is stopped.
fn a_forced_drop_keeps_the_snapshot_until_it_is_applied(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::remove_file(format!("{entities}/post.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();
    let files = generated(&path);
    let drop = files
        .iter()
        .find(|(name, _)| name.ends_with("_drop_posts_table.rs"))
        .expect("the drop migration");
    assert!(has_marker(&drop.1, WAIT_MIGRATION));
    assert!(Path::new(&snapshot_file_path(&path, "posts")).exists());

    // Case 13: the drop waits, run again: not a file moves.
    let waiting = everything(&dir);
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(everything(&dir), waiting);

    applied(&entities, &path, engine);
    assert!(!Path::new(&snapshot_file_path(&path, "posts")).exists());
    assert!(Path::new(&snapshot_file_path(&path, "users")).exists());
    assert!(!crate::atomic::interrupted(Path::new(&path)));

    // Applied and gone: nothing more to do, with or without `--force`.
    let settled = everything(&dir);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), settled);
}
on_every_engine!(a_forced_drop_keeps_the_snapshot_until_it_is_applied);

// The table a `down` brings back has its columns in the order the model
// declared them, not in the order the snapshot reader returns them.
fn a_dropped_table_comes_back_with_its_columns_in_order(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let created = generated(&path).remove(0).1;
    fs::remove_file(format!("{entities}/user.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();

    let drop = generated(&path)
        .into_iter()
        .find(|(name, _)| name.ends_with("_drop_users_table.rs"))
        .unwrap()
        .1;
    let (_, down) = drop.split_once("async fn down").unwrap();
    let order = |text: &str| -> Vec<usize> {
        ["\"username\"", "\"email\"", "\"bio\""]
            .iter()
            .map(|column| text.find(column).expect("the column"))
            .collect()
    };
    let (recreated, original) = (order(down), order(&created));
    assert!(original.is_sorted(), "{created}");
    assert!(recreated.is_sorted(), "{down}");
}
on_every_engine!(a_dropped_table_comes_back_with_its_columns_in_order);

// Case 44: the model comes back. Before the drop is applied, the drop leaves;
// once it is, the table is created again by a migration of its own, and the
// two before are left as they are.
fn a_model_that_comes_back_after_its_drop_is_created_again(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let before = everything(&dir);

    fs::remove_file(format!("{entities}/post.rs")).unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(generated(&path).len(), 2);

    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), before);

    fs::remove_file(format!("{entities}/post.rs")).unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    applied(&entities, &path, engine);
    let before = generated(&path);
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 3, "{files:?}");
    assert!(before.iter().all(|file| files.contains(file)), "{files:?}");
    let again = files.iter().find(|file| !before.contains(file)).unwrap();
    assert!(again.0.ends_with("_create_posts_table.rs"), "{files:?}");
    assert!(has_marker(&again.1, WAIT_MIGRATION));
}
on_every_engine!(a_model_that_comes_back_after_its_drop_is_created_again);

// Case 10: the last model of the project is removed. Same treatment, and
// `migration up` then records it without a single model left to read.
fn the_last_table_of_a_project_is_dropped_like_any_other(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::remove_file(format!("{entities}/post.rs")).unwrap();

    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    run_on(&entities, &path, true, engine).unwrap();
    // The run took the `mod` of the gone file out of `mod.rs`, which it wrote.
    assert_eq!(
        fs::read_to_string(format!("{entities}/mod.rs")).unwrap(),
        ""
    );
    fs::remove_file(format!("{entities}/mod.rs")).unwrap();
    fs::remove_dir(&entities).unwrap();
    crate::migration::up::apply::record_applied(&entities, &path, &marked(&path)).unwrap();

    assert!(!Path::new(&snapshot_file_path(&path, "posts")).exists());
}
on_every_engine!(the_last_table_of_a_project_is_dropped_like_any_other);

// Case 27: a table that stays gave up its key to the dropped one. Its own
// migration removes the key first, the drop comes after it in `lib.rs`.
fn the_key_of_a_table_that_stays_is_removed_before_the_drop(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/categorie.rs"), CATEGORIES).unwrap();
    fs::write(format!("{entities}/menu.rs"), MENUS_IN_CATEGORY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);

    fs::remove_file(format!("{entities}/categorie.rs")).unwrap();
    fs::write(format!("{entities}/menu.rs"), MENUS_ALONE).unwrap();
    run_on(&entities, &path, true, engine).unwrap();

    let order = run_order(&path);
    let waiting: Vec<&str> = order
        .iter()
        .map(String::as_str)
        .filter(|m| !kind_of(m).starts_with("create_"))
        .collect();
    assert_eq!(waiting.len(), 2, "{order:?}");
    assert!(waiting[0].ends_with("_alter_menus_table"), "{order:?}");
    assert!(waiting[1].ends_with("_drop_categories_table"), "{order:?}");
    let alter = generated(&path)
        .into_iter()
        .find(|(name, _)| name.ends_with("_alter_menus_table.rs"))
        .unwrap()
        .1;
    assert!(
        alter.contains("runtime::remove_foreign_key(\n            manager,\n            \"menus\""),
        "{alter}"
    );
}
on_every_engine!(the_key_of_a_table_that_stays_is_removed_before_the_drop);

// Case 26: the model that stays still points to the removed one. Making the
// models agree is the developer's job: the command stops, `--force` or not.
fn a_model_still_pointing_to_a_removed_one_stops_the_command(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/categorie.rs"), CATEGORIES).unwrap();
    fs::write(format!("{entities}/menu.rs"), MENUS_IN_CATEGORY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::remove_file(format!("{entities}/categorie.rs")).unwrap();
    let before = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine)
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            tf(
                runique_i18n::keys::cli::makemigrations::error::BELONGS_TO_UNKNOWN,
                &[
                    "menus",
                    "categorie",
                    "categorie_id",
                    "categorie",
                    entities.as_str(),
                    "categorie"
                ]
            ),
            "force: {force}"
        );
        assert_eq!(everything(&dir), before);
    }
}
on_every_engine!(a_model_still_pointing_to_a_removed_one_stops_the_command);
