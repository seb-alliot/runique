//! A table dropped.
use super::{
    super::*,
    enum_stages::on_postgres,
    key_actions::{OWNER, inline_key},
    statement_steps::{applied_models, both, steps, written},
};

pub(super) const CHILD_WITH_ENUM: &str = r#"model! { Child, table: "child", pk: id => i32, enums: { Kind: [Big, Small] },
    { name: text [required], kind: choice [enum(Kind), required], owner_id: int [required] },
    relations: { belongs_to: owner via owner_id [cascade] }, meta: { indexes: [(name)] } }"#;

// The file that drops a table is its creation read the other way: `up` drops
// the table if it is there; `down` creates the table with its key inside,
// then its indexes. The enum nothing uses any more goes after it, in a file
// of its own, and comes back before it.
fn a_dropped_table_comes_back_from_its_way_back(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(
        &dir,
        &[("owner", OWNER), ("child", CHILD_WITH_ENUM)],
        engine,
    );
    fs::remove_file(format!("{entities}/child.rs")).unwrap();
    run_on(&entities, &path, true, engine).unwrap();

    let file = migration(&path, "drop_child_table");
    let (up, down) = up_and_down(&file);
    assert_eq!(steps(up), ["drop table child"]);
    assert!(
        up.contains(
            "                .table(Alias::new(\"child\"))\n                .if_exists()\n"
        ),
        "{up}"
    );
    assert_eq!(
        steps(down),
        [
            "create table child",
            "add index idx_child_name",
            "add index idx_child_owner_id"
        ]
    );
    assert!(
        down.contains(&inline_key(
            "child", "owner_id", "owner", "Cascade", "NoAction"
        )),
        "{down}"
    );
    let of_enum = migration(&path, "drop_kind_enum");
    assert_eq!(
        both(&of_enum),
        (
            on_postgres(engine, &["drop enum kind"]),
            on_postgres(engine, &["create enum kind"])
        )
    );
    assert_eq!(
        of_enum
            .contains(r#"runtime::create_enum_type(manager, "kind", &["Big", "Small"]).await?;"#),
        matches!(engine.engine, DatabaseEngine::PostgreSQL),
        "{of_enum}"
    );
    let modules = written(&path);
    assert_eq!(
        modules[modules.len() - 2..],
        ["drop_child_table", "drop_kind_enum"]
    );
    assert!(
        !down.contains("drop_table") && !down.contains("if_exists"),
        "{down}"
    );
    let lines: Vec<&str> = file.lines().take(2).collect();
    assert_eq!(lines[0], WAIT_MIGRATION);
    assert!(
        lines[1].starts_with("// runique: from m") && lines[1].ends_with("_create_child_table"),
        "{lines:?}"
    );
}
on_every_engine!(a_dropped_table_comes_back_from_its_way_back);
