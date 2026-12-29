//! The five actions of a key.
use super::{
    super::*,
    statement_steps::{applied_models, steps, write_and_run, written},
};

pub(super) const OWNER: &str =
    r#"model! { Owner, table: "owner", pk: id => i32, { name: text [required], } }"#;
const CHILD: &str = r#"model! { Child, table: "child", pk: id => i32, {
    a_id: int [nullable], b_id: int [nullable], c_id: int [nullable], d_id: int [nullable], e_id: int [nullable], f_id: int [nullable] },
    relations: {
        belongs_to: owner via a_id [no_action, cascade],
        belongs_to: owner via b_id [cascade, set_null],
        belongs_to: owner via c_id [set_null, restrict],
        belongs_to: owner via d_id [restrict, set_default],
        belongs_to: owner via e_id [set_default, no_action],
        belongs_to: owner via f_id [cascade],
    } }"#;

/// A key in the `CREATE TABLE` of its table.
pub(super) fn inline_key(
    table: &str,
    from: &str,
    to: &str,
    on_delete: &str,
    on_update: &str,
) -> String {
    format!(
        "                    .foreign_key(\n                        ForeignKey::create()\n                            .name(\"{table}_{from}_{to}_fkey\")\n                            .from(Alias::new(\"{table}\"), Alias::new(\"{from}\"))\n                            .to(Alias::new(\"{to}\"), Alias::new(\"id\"))\n                            .on_delete(ForeignKeyAction::{on_delete})\n                            .on_update(ForeignKeyAction::{on_update})\n                    )\n"
    )
}

// Each of the five actions, as the action on delete and as the one on update,
// and the default (`NoAction`) of an update that isn't given. Each key has an
// index of its own, created after the table; the table it points to is
// created before it, though it comes after in the alphabet.
fn the_five_actions_of_a_key_are_written_for_delete_and_for_update(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    write_and_run(
        &entities,
        &path,
        &[("child", CHILD), ("owner", OWNER)],
        false,
        engine,
    );
    assert_eq!(written(&path), ["create_owner_table", "create_child_table"]);

    let file = migration(&path, "create_child_table");
    let (up, down) = up_and_down(&file);
    let mut last = 0;
    for (from, on_delete, on_update) in [
        ("a_id", "NoAction", "Cascade"),
        ("b_id", "Cascade", "SetNull"),
        ("c_id", "SetNull", "Restrict"),
        ("d_id", "Restrict", "SetDefault"),
        ("e_id", "SetDefault", "NoAction"),
        ("f_id", "Cascade", "NoAction"),
    ] {
        let key = inline_key("child", from, "owner", on_delete, on_update);
        let at = up.find(&key).unwrap_or_else(|| panic!("{key} in {up}"));
        assert!(at > last, "{from}: the keys follow the columns");
        last = at;
    }
    assert_eq!(up.matches(".foreign_key(").count(), 6);
    assert_eq!(
        steps(up),
        [
            "create table child",
            "add index idx_child_a_id",
            "add index idx_child_b_id",
            "add index idx_child_c_id",
            "add index idx_child_d_id",
            "add index idx_child_e_id",
            "add index idx_child_f_id",
        ]
    );
    assert_eq!(steps(down), ["drop table child"]);
}
on_every_engine!(the_five_actions_of_a_key_are_written_for_delete_and_for_update);

// A key added to a table that exists carries its actions too, and goes away
// with them in `down`.
fn a_key_added_later_keeps_its_actions_and_its_way_back(engine: &TestEngine) {
    for (action, on_delete, on_update) in [
        ("[no_action]", "NoAction", "NoAction"),
        ("[cascade, restrict]", "Cascade", "Restrict"),
        ("[set_null, set_default]", "SetNull", "SetDefault"),
        ("[restrict, set_null]", "Restrict", "SetNull"),
        ("[set_default, cascade]", "SetDefault", "Cascade"),
    ] {
        let dir = TempDir::new();
        let before =
            r#"model! { Child, table: "child", pk: id => i32, { owner_id: int [nullable] } }"#;
        let (entities, path) = applied_models(&dir, &[("owner", OWNER), ("child", before)], engine);
        let after = format!(
            r#"model! {{ Child, table: "child", pk: id => i32, {{ owner_id: int [nullable] }}, relations: {{ belongs_to: owner via owner_id {action} }} }}"#
        );
        write_and_run(&entities, &path, &[("child", &after)], true, engine);

        let alter = migration(&path, "alter_child_table");
        let (up, down) = up_and_down(&alter);
        assert!(
            up.contains(&format!(
                "            ForeignKey::create()\n                .name(\"child_owner_id_owner_fkey\")\n                .from(Alias::new(\"child\"), Alias::new(\"owner_id\"))\n                .to(Alias::new(\"owner\"), Alias::new(\"id\"))\n                .on_delete(ForeignKeyAction::{on_delete})\n                .on_update(ForeignKeyAction::{on_update})\n"
            )),
            "{action}: {up}"
        );
        assert_eq!(
            steps(up),
            [
                "add index idx_child_owner_id",
                "add key child_owner_id_owner_fkey"
            ]
        );
        assert_eq!(
            steps(down),
            [
                "drop key child_owner_id_owner_fkey",
                "drop index idx_child_owner_id"
            ]
        );
    }
}
on_every_engine!(a_key_added_later_keeps_its_actions_and_its_way_back);
