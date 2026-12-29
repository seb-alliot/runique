//! An altered table: the place of each statement.
use super::{
    super::*,
    key_actions::OWNER,
    statement_steps::{applied_models, both, write_and_run, written},
};

const RIVAL: &str =
    r#"model! { Rival, table: "rival", pk: id => i32, { name: text [required], } }"#;
const OTHER: &str =
    r#"model! { Other, table: "other", pk: id => i32, { name: text [required], } }"#;
const SHOP_BEFORE: &str = r#"model! { Shop, table: "shop", pk: id => i32, {
    name: text [required], city: text [required], title: text [required], cap: text [required, max_length: 20],
    old_note: text [nullable], owner_id: int [required], rival_id: int [required], other_id: int [required] },
    relations: { belongs_to: owner via owner_id [cascade], belongs_to: rival via rival_id [restrict] },
    meta: { indexes: [(city), (name)] } }"#;
const SHOP_AFTER: &str = r#"model! { Shop, table: "bakery", changed_from: "shop", pk: id => i32, {
    name: text [required], city: text [required], label: text [required, changed_from: "title"], cap: text [required, max_length: 30],
    extra: int [nullable], owner_id: int [required], rival_id: int [required], other_id: int [required] },
    relations: { belongs_to: owner via owner_id [cascade], belongs_to: other via other_id [set_default, cascade] },
    meta: { indexes: [(city), (cap)] } }"#;

// Every statement an alteration has, in two migrations: the table, with the
// indexes and the keys named after it; then the key and the index that go,
// the column it renames, the one it changes, the column, the index and the
// key that come, and last the column that goes. `down` is the same list
// backwards, each statement undone; the table takes its former name last.
fn an_altered_table_runs_its_statements_in_order_and_undoes_them_backwards(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(
        &dir,
        &[
            ("owner", OWNER),
            ("rival", RIVAL),
            ("other", OTHER),
            ("shop", SHOP_BEFORE),
        ],
        engine,
    );
    let applied_module = written(&path).len();
    write_and_run(&entities, &path, &[("shop", SHOP_AFTER)], true, engine);
    assert_eq!(
        written(&path)[applied_module..],
        ["rename_bakery_table", "alter_bakery_table"]
    );

    let renaming = migration(&path, "rename_bakery_table");
    let alter = migration(&path, "alter_bakery_table");
    let (renamed_up, renamed_down) = both(&renaming);
    let (altered_up, altered_down) = both(&alter);
    let up_steps = [renamed_up, altered_up].concat();
    let down_steps = [altered_down, renamed_down].concat();
    assert_eq!(
        up_steps,
        [
            "rename table shop bakery",
            "add index idx_bakery_city",
            "drop index idx_shop_city",
            "add index idx_bakery_owner_id",
            "drop index idx_shop_owner_id",
            "rename key shop_owner_id_owner_fkey bakery_owner_id_owner_fkey",
            "drop key shop_rival_id_rival_fkey",
            "drop index idx_shop_name",
            "drop index idx_shop_rival_id",
            "rename column title label",
            "modify column cap",
            "add column extra",
            "add index idx_bakery_cap",
            "add index idx_bakery_other_id",
            "add key bakery_other_id_other_fkey",
            "drop column old_note",
        ]
    );
    assert_eq!(
        down_steps,
        [
            "add column old_note",
            "drop key bakery_other_id_other_fkey",
            "drop index idx_bakery_other_id",
            "drop index idx_bakery_cap",
            "drop column extra",
            "modify column cap",
            "rename column label title",
            "add index idx_shop_rival_id",
            "add index idx_shop_name",
            "add key shop_rival_id_rival_fkey",
            "rename key bakery_owner_id_owner_fkey shop_owner_id_owner_fkey",
            "add index idx_shop_owner_id",
            "drop index idx_bakery_owner_id",
            "add index idx_shop_city",
            "drop index idx_bakery_city",
            "rename table bakery shop",
        ]
    );

    let up = [up_and_down(&renaming).0, up_and_down(&alter).0].concat();
    let down = [up_and_down(&alter).1, up_and_down(&renaming).1].concat();
    // What each statement says, and what its way back says.
    assert!(
        up.contains(r#".table(Alias::new("shop"), Alias::new("bakery"))"#),
        "{up}"
    );
    assert!(
        down.contains(r#".table(Alias::new("bakery"), Alias::new("shop"))"#),
        "{down}"
    );
    assert!(
        up.contains(r#".rename_column(Alias::new("title"), Alias::new("label"))"#),
        "{up}"
    );
    assert!(
        down.contains(r#".rename_column(Alias::new("label"), Alias::new("title"))"#),
        "{down}"
    );
    assert!(
        up.contains(
            r#".modify_column(ColumnDef::new(Alias::new("cap")).string_len(30).not_null())"#
        ),
        "{up}"
    );
    assert!(
        down.contains(
            r#".modify_column(ColumnDef::new(Alias::new("cap")).string_len(20).not_null())"#
        ),
        "{down}"
    );
    assert!(
        up.contains(r#".add_column(ColumnDef::new(Alias::new("extra")).integer().null())"#),
        "{up}"
    );
    assert!(
        down.contains(r#".add_column(ColumnDef::new(Alias::new("old_note")).string().null())"#),
        "{down}"
    );
    assert!(
        up.contains(
            "            \"bakery\",\n            ForeignKey::create()\n                .name(\"bakery_other_id_other_fkey\")\n                .from(Alias::new(\"bakery\"), Alias::new(\"other_id\"))\n                .to(Alias::new(\"other\"), Alias::new(\"id\"))\n                .on_delete(ForeignKeyAction::SetDefault)\n                .on_update(ForeignKeyAction::Cascade)\n"
        ),
        "{up}"
    );
    assert!(
        down.contains(
            "            \"bakery\",\n            ForeignKey::create()\n                .name(\"shop_rival_id_rival_fkey\")\n                .from(Alias::new(\"bakery\"), Alias::new(\"rival_id\"))\n                .to(Alias::new(\"rival\"), Alias::new(\"id\"))\n                .on_delete(ForeignKeyAction::Restrict)\n                .on_update(ForeignKeyAction::NoAction)\n"
        ),
        "{down}"
    );
    // The index created again is the one that was dropped, on the table as
    // it is called at that moment.
    assert!(
        up.contains("runtime::drop_index(manager, \"bakery\", \"idx_shop_name\")"),
        "{up}"
    );
    assert!(
        down.contains(".name(\"idx_shop_name\")\n")
            && down.contains(".table(Alias::new(\"bakery\"))\n"),
        "{down}"
    );
    // The first lines of a migration that renames a table.
    let head: Vec<&str> = renaming.lines().take(3).collect();
    assert_eq!(
        head,
        [
            WAIT_MIGRATION,
            "// runique: from none",
            "// runique: renamed table shop"
        ]
    );
}
on_every_engine!(an_altered_table_runs_its_statements_in_order_and_undoes_them_backwards);
