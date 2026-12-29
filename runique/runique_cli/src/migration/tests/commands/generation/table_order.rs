//! The order of the tables.
use super::{
    super::*,
    statement_steps::{applied_models, both, strings, write_and_run, written},
};

pub(super) fn plain(table: &str, extra: &str) -> String {
    format!(r#"model! {{ M, table: "{table}", pk: id => i32, {{ n: text [required], {extra} }} }}"#)
}

fn pointing(table: &str, to: &str) -> String {
    format!(
        r#"model! {{ M, table: "{table}", pk: id => i32, {{ to_id: int [nullable] }}, relations: {{ belongs_to: {to} via to_id [cascade] }} }}"#
    )
}

// The tables of a run go in this order: those that are renamed, by name; the
// new ones, each after the new tables it points to (the names tie them);
// those that change, by name; and last those that are dropped, the one that
// points to another before it.
fn the_tables_of_a_run_are_ordered_by_what_they_do_to_the_schema(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(
        &dir,
        &[
            ("old_b", &plain("old_b", "")),
            ("old_a", &plain("old_a", "")),
            ("e_two", &plain("e_two", "")),
            ("e_one", &plain("e_one", "")),
            ("d_parent", &plain("d_parent", "")),
            ("d_child", &pointing("d_child", "d_parent")),
        ],
        engine,
    );
    let before = written(&path).len();

    fs::remove_file(format!("{entities}/d_parent.rs")).unwrap();
    fs::remove_file(format!("{entities}/d_child.rs")).unwrap();
    let renamed = |new: &str, old: &str| {
        format!(
            r#"model! {{ M, table: "{new}", changed_from: "{old}", pk: id => i32, {{ n: text [required], }} }}"#
        )
    };
    write_and_run(
        &entities,
        &path,
        &[
            ("n_a", &pointing("n_a", "n_b")),
            ("n_b", &pointing("n_b", "n_c")),
            ("n_c", &plain("n_c", "")),
            ("n_0", &plain("n_0", "")),
            ("e_two", &plain("e_two", "extra: int [nullable],")),
            ("e_one", &plain("e_one", "extra: int [nullable],")),
            ("old_b", &renamed("r_b", "old_b")),
            ("old_a", &renamed("r_a", "old_a")),
        ],
        true,
        engine,
    );

    assert_eq!(
        written(&path)[before..],
        [
            "rename_r_a_table",
            "rename_r_b_table",
            "create_n_0_table",
            "create_n_c_table",
            "create_n_b_table",
            "create_n_a_table",
            "alter_e_one_table",
            "alter_e_two_table",
            "drop_d_child_table",
            "drop_d_parent_table",
        ]
    );
    // The creation of a table that points to another one finds it there.
    assert_eq!(
        both(&migration(&path, "create_n_a_table")).0,
        ["create table n_a", "add index idx_n_a_to_id"]
    );
    assert_eq!(
        both(&migration(&path, "rename_r_b_table")),
        (
            strings(&["rename table old_b r_b"]),
            strings(&["rename table r_b old_b"])
        )
    );
}
on_every_engine!(the_tables_of_a_run_are_ordered_by_what_they_do_to_the_schema);
