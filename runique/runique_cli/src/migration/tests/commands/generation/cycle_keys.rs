//! Keys between new tables.
use super::{
    super::*,
    key_actions::inline_key,
    statement_steps::{steps, write_and_run, written},
};

const CYCLE_A: &str = r#"model! { A, table: "a", pk: id => i32, { b_id: int [nullable] }, relations: { belongs_to: b via b_id [cascade] } }"#;
const CYCLE_B: &str = r#"model! { B, table: "b", pk: id => i32, { a_id: int [nullable] }, relations: { belongs_to: a via a_id [set_null, cascade] } }"#;

// Two new tables that point to each other: the first has its key to the
// second only on SQLite, which takes keys inside the table; elsewhere the
// second adds it once it exists, and its way back removes it before the
// table goes. The second table's own key to the first stays in its table.
fn tables_pointing_to_each_other_close_their_cycle_with_a_key_of_their_own(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    write_and_run(
        &entities,
        &path,
        &[("b", CYCLE_B), ("a", CYCLE_A)],
        false,
        engine,
    );
    assert_eq!(written(&path), ["create_a_table", "create_b_table"]);

    let first = migration(&path, "create_a_table");
    let (up, down) = up_and_down(&first);
    assert_eq!(steps(up), ["create table a", "add index idx_a_b_id"]);
    assert_eq!(steps(down), ["drop table a"]);
    assert!(
        up.contains("        let mut table = Table::create();\n"),
        "{up}"
    );
    assert_eq!(up.matches(".foreign_key(").count(), 1, "{up}");
    assert!(
        up.contains("        if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Sqlite {\n            table.foreign_key(\n                ForeignKey::create()\n                    .name(\"a_b_id_b_fkey\")\n                    .from(Alias::new(\"a\"), Alias::new(\"b_id\"))\n                    .to(Alias::new(\"b\"), Alias::new(\"id\"))\n                    .on_delete(ForeignKeyAction::Cascade)\n                    .on_update(ForeignKeyAction::NoAction));\n        }\n        manager.create_table(table.to_owned()).await?;\n"),
        "{up}"
    );

    let second = migration(&path, "create_b_table");
    let (up, down) = up_and_down(&second);
    assert_eq!(
        steps(up),
        [
            "create table b",
            "add index idx_b_a_id",
            "add cycle key a_b_id_b_fkey"
        ]
    );
    assert_eq!(
        steps(down),
        ["drop cycle key a_b_id_b_fkey", "drop table b"]
    );
    assert!(!up.contains("table.foreign_key("), "{up}");
    assert!(
        up.contains(&inline_key("b", "a_id", "a", "SetNull", "Cascade")),
        "{up}"
    );
    assert!(
        up.contains("        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {\n            manager\n                .create_foreign_key(\n                    ForeignKey::create()\n                        .name(\"a_b_id_b_fkey\")\n                        .from(Alias::new(\"a\"), Alias::new(\"b_id\"))\n                        .to(Alias::new(\"b\"), Alias::new(\"id\"))\n                        .on_delete(ForeignKeyAction::Cascade)\n                        .on_update(ForeignKeyAction::NoAction)\n                        .to_owned(),\n                )\n                .await?;\n        }\n"),
        "{up}"
    );
    assert!(
        down.contains("        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {\n            manager\n                .drop_foreign_key(\n                    ForeignKey::drop()\n                        .table(Alias::new(\"a\"))\n                        .name(\"a_b_id_b_fkey\")\n                        .to_owned(),\n                )\n                .await?;\n        }\n"),
        "{down}"
    );
}
on_every_engine!(tables_pointing_to_each_other_close_their_cycle_with_a_key_of_their_own);

// A table that points to itself is no cycle: its key stays in its table.
fn a_key_to_its_own_table_stays_in_the_table(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    let tree = r#"model! { Tree, table: "tree", pk: id => i32, { parent_id: int [nullable] }, relations: { belongs_to: tree via parent_id [cascade] } }"#;
    write_and_run(&entities, &path, &[("tree", tree)], false, engine);

    let file = migration(&path, "create_tree_table");
    let (up, down) = up_and_down(&file);
    assert_eq!(
        steps(up),
        ["create table tree", "add index idx_tree_parent_id"]
    );
    assert_eq!(steps(down), ["drop table tree"]);
    assert!(
        up.contains(&inline_key(
            "tree",
            "parent_id",
            "tree",
            "Cascade",
            "NoAction"
        )),
        "{up}"
    );
    assert!(!up.contains("let mut table"), "{up}");
}
on_every_engine!(a_key_to_its_own_table_stays_in_the_table);
