//! What `makemigrations` writes, action by action: the `up` of each case, its
//! `down` (the `up` read backwards), the place it has in its file and the
//! place its file has in the run. The files are read through `steps`, which
//! lists the statements of a body in order; what one statement holds is
//! checked on the text itself.
use super::*;

/// What a body writes, statement by statement and in order, each as a verb
/// and the names it holds: `add column extra`, `rename table shop bakery`.
fn steps(body: &str) -> Vec<String> {
    // (what the statement starts with, names to skip, names to keep, verb)
    const STATEMENTS: [(&str, usize, usize, &str); 24] = [
        ("Table::create()", 0, 1, "create table"),
        ("Table::drop()", 0, 1, "drop table"),
        ("Table::rename()", 0, 2, "rename table"),
        (".rename_column(", 0, 2, "rename column"),
        (".add_column(", 0, 1, "add column"),
        ("runtime::drop_column(", 1, 1, "drop column"),
        (".modify_column(", 0, 1, "modify column"),
        ("Query::update()", 0, 2, "fill"),
        ("runtime::fill_empty_rows(", 0, 2, "fill empty"),
        ("runtime::drop_unique(", 1, 1, "drop unique"),
        ("Index::create()", 0, 1, "add index"),
        ("runtime::drop_index(", 1, 1, "drop index"),
        ("runtime::add_foreign_key(", 1, 1, "add key"),
        ("runtime::remove_foreign_key(", 1, 1, "drop key"),
        ("runtime::rename_foreign_key(", 1, 2, "rename key"),
        (".create_foreign_key(", 0, 1, "add cycle key"),
        (".drop_foreign_key(", 1, 1, "drop cycle key"),
        ("runtime::create_enum_type(", 0, 1, "create enum"),
        ("runtime::rename_enum_type(", 0, 2, "rename enum"),
        ("runtime::rename_enum_value(", 0, 3, "rename value"),
        ("runtime::merge_enum_value(", 0, 3, "merge value"),
        ("runtime::add_enum_value(", 0, 2, "add value"),
        ("runtime::remove_enum_value(", 0, 2, "remove value"),
        ("runtime::drop_enum_type(", 0, 1, "drop enum"),
    ];
    let names = |from: usize, skip: usize, keep: usize| -> String {
        body[from..]
            .split('"')
            .skip(1)
            .step_by(2)
            .skip(skip)
            .take(keep)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut found: Vec<(usize, String)> = Vec::new();
    for (start, skip, keep, verb) in STATEMENTS {
        for (at, _) in body.match_indices(start) {
            // The primary key of several columns, inside its table: no
            // statement of its own.
            if body[..at].ends_with(".primary_key(") {
                continue;
            }
            found.push((at, format!("{verb} {}", names(at, skip, keep))));
        }
    }
    for (at, _) in body.match_indices("// WARNING: value ") {
        found.push((at, format!("warn value {}", names(at, 0, 2))));
    }
    found.sort();
    found.into_iter().map(|(_, step)| step).collect()
}

fn strings(steps: &[&str]) -> Vec<String> {
    steps.iter().map(ToString::to_string).collect()
}

/// The `up` and the `down` of a migration, as their statements.
fn both(content: &str) -> (Vec<String>, Vec<String>) {
    let (up, down) = up_and_down(content);
    (steps(up), steps(down))
}

/// Writes `models` (file name, model) and runs the command.
fn write_and_run(
    entities: &str,
    path: &str,
    models: &[(&str, &str)],
    force: bool,
    engine: &TestEngine,
) {
    for (file, model) in models {
        fs::write(format!("{entities}/{file}.rs"), model).unwrap();
    }
    run_on(entities, path, force, engine).unwrap();
}

/// A project whose `models` are migrated and applied.
fn applied_models(dir: &TempDir, models: &[(&str, &str)], engine: &TestEngine) -> (String, String) {
    nothing_applied(engine);
    let (entities, path) = project(dir);
    write_and_run(&entities, &path, models, false, engine);
    applied(&entities, &path, engine);
    (entities, path)
}

/// The migrations a run wrote, in the order they run, without their date.
fn written(path: &str) -> Vec<String> {
    migration_names(path)
}

// ── Columns of a created table ───────────────────────────────────────────────

const KITCHEN: &str = r#"model! { Kitchen, table: "kitchen", pk: id => i32, enums: { Mood: [Happy, Sad] }, {
    a_text: text [required], a_len: text [required, max_length: 40], a_area: textarea [nullable], a_char: char [nullable],
    a_i8: i8 [nullable], a_i16: i16 [required], a_int: int [default: 7], a_big: bigint [nullable], a_u32: u32 [nullable], a_u64: u64 [nullable],
    a_float: float [nullable], a_f32: f32 [nullable], a_dec: decimal [nullable, max_digits: 10, decimal_places: 2],
    a_bool: bool, a_date: date [nullable], a_time: time [nullable], a_dt: datetime [nullable], a_ts: timestamp [nullable], a_tz: timestamp_tz [nullable],
    a_uuid: uuid [nullable], a_json: json [nullable], a_jb: json_binary [nullable], a_ip: ip [nullable], a_cidr: cidr [nullable], a_mac: mac_address [nullable], a_iv: interval [nullable],
    a_bin: binary [nullable], a_bin16: binary [nullable, max_length: 16], a_vb: var_binary [nullable], a_vb32: var_binary [nullable, max_length: 32], a_blob: blob [nullable],
    a_mail: email [nullable], a_uniq: text [required, unique], a_nuniq: text [nullable, unique], a_u32u: u32 [required, unique],
    d_text: text [required, default: "hi"], d_bool: bool [default: true], d_float: float [required, default: 1.5], d_neg: int [default: -3],
    d_dec: decimal [required, default: 2.5, max_digits: 6, decimal_places: 2], d_enum: choice [enum(Mood), default: "Sad", required],
    a_mood: choice [enum(Mood), nullable], created: datetime [auto_now], touched: datetime [auto_now_update] } }"#;

const KITCHEN_COLUMNS: &[(&str, &str)] = &[
    ("a_text", "string().not_null()"),
    ("a_len", "string_len(40).not_null()"),
    ("a_area", "text().null()"),
    ("a_char", "string().null()"),
    ("a_i8", "tiny_integer().null()"),
    ("a_i16", "small_integer().not_null()"),
    ("a_int", "integer().not_null().default(7)"),
    ("a_big", "big_integer().null()"),
    ("a_u32", "unsigned().null()"),
    ("a_u64", "big_unsigned().null()"),
    ("a_float", "double().null()"),
    ("a_f32", "float().null()"),
    ("a_dec", "decimal_len(10, 2).null()"),
    ("a_bool", "boolean().not_null()"),
    ("a_date", "date().null()"),
    ("a_time", "time().null()"),
    ("a_dt", "date_time().null()"),
    ("a_ts", "date_time().null()"),
    ("a_tz", "timestamp_with_time_zone().null()"),
    ("a_uuid", "uuid().null()"),
    ("a_json", "json().null()"),
    ("a_jb", "json().null()"),
    ("a_ip", "string().null()"),
    ("a_cidr", "string().null()"),
    ("a_mac", "string().null()"),
    ("a_iv", "string().null()"),
    ("a_bin", "binary_len(255).null()"),
    ("a_bin16", "binary_len(16).null()"),
    ("a_vb", "var_binary(255).null()"),
    ("a_vb32", "var_binary(32).null()"),
    ("a_blob", "blob().null()"),
    ("a_mail", "string_len(254).null()"),
    ("a_uniq", "string().not_null().unique_key()"),
    ("a_nuniq", "string().null().unique_key()"),
    ("a_u32u", "unsigned().not_null().unique_key()"),
    ("d_text", r#"string().not_null().default("hi")"#),
    ("d_bool", "boolean().not_null().default(true)"),
    ("d_float", "double().not_null().default(1.5)"),
    ("d_neg", "integer().not_null().default(- 3)"),
    ("d_dec", "decimal_len(6, 2).not_null().default(2.5)"),
    ("d_enum", ""),
    ("a_mood", ""),
    (
        "created",
        "date_time().not_null().default(Expr::current_timestamp())",
    ),
    (
        "touched",
        "date_time().not_null().default(Expr::current_timestamp())",
    ),
];

/// The column an enum field is, as the file writes it: the Postgres type
/// there, a string elsewhere.
fn enum_column(name: &str, tail: &str) -> String {
    format!(
        r#"ColumnDef::new_with_type(Alias::new("{name}"), if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {{ ColumnType::Enum {{ name: Alias::new("Mood").into_iden(), variants: vec![Alias::new("Happy").into_iden(), Alias::new("Sad").into_iden()] }} }} else {{ ColumnType::String(Default::default()) }}){tail}"#
    )
}

// Every column type a model can declare, with its length, its decimals, its
// default, `required` or `nullable` and `unique`, written as the model says,
// in the model's order; the table is one statement and its way back is its
// drop.
fn a_created_table_writes_every_column_type_in_the_order_of_the_model(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    write_and_run(&entities, &path, &[("kitchen", KITCHEN)], false, engine);

    let file = migration(&path, "create_kitchen_table");
    let (up, down) = up_and_down(&file);
    let mut last = up
        .find(r#".col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())"#)
        .expect("the key first");
    let mut expected = vec![];
    for (name, definition) in KITCHEN_COLUMNS {
        let line = match *name {
            "d_enum" => enum_column(name, r#".not_null().default("Sad")"#),
            "a_mood" => enum_column(name, ".null()"),
            _ => format!(r#"ColumnDef::new(Alias::new("{name}")).{definition}"#),
        };
        let line = format!("                    .col({line})\n");
        expected.push(line.clone());
        let at = up.find(&line).unwrap_or_else(|| panic!("`{line}` in {up}"));
        assert!(at > last, "`{name}` is out of the model's order");
        last = at;
    }
    // Every column of the model is there, and nothing else.
    assert_eq!(up.matches(".col(").count(), expected.len() + 1, "{up}");

    assert_eq!(steps(up), ["create table kitchen"]);
    assert_eq!(steps(down), ["drop table kitchen"]);
    assert!(!down.contains(".if_exists()"), "{down}");
    let lines: Vec<&str> = file.lines().take(3).collect();
    assert_eq!(lines[..2], [WAIT_MIGRATION, "// runique: from none"]);
    assert!(!file.contains(RENAMED_TABLE), "{file}");
}
on_every_engine!(a_created_table_writes_every_column_type_in_the_order_of_the_model);

// A column of a table that already exists is written as the same definition.
fn an_added_column_has_the_definition_a_created_one_has(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(&dir, &[("user", USERS)], engine);
    let model = USERS.replace(
        "email: text [required], }",
        r#"email: text [required], a_len: text [required, max_length: 40, default: "x"], a_dec: decimal [nullable, max_digits: 10, decimal_places: 2], a_uniq: text [nullable, unique], a_tz: timestamp_tz [nullable], a_big: bigint [nullable], a_mood: choice [enum(Mood), nullable], }"#,
    ).replace("pk: id => i32,", "pk: id => i32, enums: { Mood: [Happy, Sad] },");
    write_and_run(&entities, &path, &[("user", &model)], false, engine);

    let alter = migration(&path, "alter_users_table");
    let (up, down) = up_and_down(&alter);
    for definition in [
        r#"ColumnDef::new(Alias::new("a_len")).string_len(40).not_null().default("x")"#,
        r#"ColumnDef::new(Alias::new("a_dec")).decimal_len(10, 2).null()"#,
        r#"ColumnDef::new(Alias::new("a_uniq")).string().null().unique_key()"#,
        r#"ColumnDef::new(Alias::new("a_tz")).timestamp_with_time_zone().null()"#,
        r#"ColumnDef::new(Alias::new("a_big")).big_integer().null()"#,
    ] {
        assert!(
            up.contains(&format!(".add_column({definition})")),
            "{definition} in {up}"
        );
    }
    assert!(
        up.contains(&format!(
            ".add_column({})",
            enum_column("a_mood", ".null()")
        )),
        "{up}"
    );
    let sorted = |mut list: Vec<String>| {
        list.sort();
        list
    };
    assert_eq!(
        sorted(steps(up)),
        [
            "add column a_big",
            "add column a_dec",
            "add column a_len",
            "add column a_mood",
            "add column a_tz",
            // SQLite, which refuses the uniqueness there, has its own.
            "add column a_uniq",
            "add column a_uniq"
        ]
    );
    assert_eq!(
        sorted(steps(down)),
        [
            "drop column a_big",
            "drop column a_dec",
            "drop column a_len",
            "drop column a_mood",
            "drop column a_tz",
            "drop column a_uniq"
        ]
    );
}
on_every_engine!(an_added_column_has_the_definition_a_created_one_has);

// The columns are kept by name in a map that remembers their order: a plain
// `HashMap` wrote them in an order that changed from one run to the next, and
// `down`, which is `up` backwards, was shuffled the same way.
fn added_columns_come_in_the_order_of_the_model(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(&dir, &[("user", USERS)], engine);
    let model = USERS.replace(
        "email: text [required], }",
        "email: text [required], c1: int [nullable], c2: int [nullable], c3: int [nullable], c4: int [nullable], c5: int [nullable], c6: int [nullable], }",
    );
    write_and_run(&entities, &path, &[("user", &model)], false, engine);

    let (up, down) = both(&migration(&path, "alter_users_table"));
    let added: Vec<String> = (1..=6).map(|n| format!("add column c{n}")).collect();
    let dropped: Vec<String> = (1..=6).rev().map(|n| format!("drop column c{n}")).collect();
    assert_eq!(up, added);
    assert_eq!(down, dropped);
}
on_every_engine!(added_columns_come_in_the_order_of_the_model);

// ── The key of a table ───────────────────────────────────────────────────────

const THING: &str =
    r#"model! { Thing, table: "thing", pk: id => KEY, { label: text [required], } }"#;

// The key follows the model: what it says (`i64`, `uuid`), or the feature of
// the project when it says `Pk`; only an integer key counts up by itself.
fn the_key_of_a_table_follows_the_model_and_the_project(engine: &TestEngine) {
    let counting = ".not_null().auto_increment().primary_key())";
    let plain = ".not_null().primary_key())";
    let cases: [(&str, &[&str], String); 7] = [
        ("Pk", &[], format!("integer(){counting}")),
        ("i32", &[], format!("integer(){counting}")),
        ("i64", &[], format!("big_integer(){counting}")),
        ("uuid", &[], format!("uuid(){plain}")),
        ("Pk", &["big-pk"], format!("big_integer(){counting}")),
        ("Pk", &["pk-uuid"], format!("uuid(){plain}")),
        ("i32", &["big-pk"], format!("integer(){counting}")),
    ];
    for (key, features, definition) in cases {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(format!("{entities}/thing.rs"), THING.replace("KEY", key)).unwrap();
        run_with(&entities, &path, false, engine, features).unwrap();

        let file = migration(&path, "create_thing_table");
        let line =
            format!(r#"                    .col(ColumnDef::new(Alias::new("id")).{definition}"#);
        assert!(
            file.contains(&format!("{line}\n")),
            "{key} {features:?}: {file}"
        );
        assert_eq!(
            file.matches("auto_increment").count(),
            usize::from(!definition.starts_with("uuid"))
        );
    }
}
on_every_engine!(the_key_of_a_table_follows_the_model_and_the_project);

// ── The five actions of a key ────────────────────────────────────────────────

const OWNER: &str =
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
fn inline_key(table: &str, from: &str, to: &str, on_delete: &str, on_update: &str) -> String {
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

// ── An altered table: the place of each statement ────────────────────────────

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

// ── A column that changes ────────────────────────────────────────────────────

/// `before` migrated and applied, then `after`: the alteration of `table`.
fn altered(
    table: &str,
    before: &str,
    after: &str,
    force: bool,
    engine: &TestEngine,
) -> (String, String) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(&dir, &[("model", before)], engine);
    write_and_run(&entities, &path, &[("model", after)], force, engine);
    let alter = migration(&path, &format!("alter_{table}_table"));
    let (up, down) = up_and_down(&alter);
    (up.to_string(), down.to_string())
}

const SQLITE_CANNOT_MODIFY: &str =
    "if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {";

// What changes in a column's definition is one `modify_column`, written with
// the whole new definition; `down` gives the old one back. SQLite cannot alter
// a column: the statement is written, guarded, and the file says so.
fn a_redefined_column_is_written_with_its_new_definition_and_its_old_one_back(engine: &TestEngine) {
    let prices = r#"model! { Item, table: "items", pk: id => i32, { price: decimal [required, max_digits: 10, decimal_places: 2], } }"#;
    let unique = USERS.replace("email: text [required]", "email: text [required, unique]");
    let cases: [(&str, String, String, &str, &str, &str); 7] = [
        (
            "users",
            USERS.to_string(),
            USERS.replace(
                "username: text [required]",
                "username: text [required, max_length: 30]",
            ),
            "username",
            "string_len(30).not_null()",
            "string().not_null()",
        ),
        (
            "users",
            USERS.to_string(),
            USERS.replace("email: text [required]", "email: text [nullable]"),
            "email",
            "string().null()",
            "string().not_null()",
        ),
        (
            "users",
            USERS.replace("email: text [required]", "email: text [nullable]"),
            USERS.to_string(),
            "email",
            "string().not_null()",
            "string().null()",
        ),
        (
            "users",
            USERS.to_string(),
            unique.clone(),
            "email",
            "string().not_null().unique_key()",
            "string().not_null()",
        ),
        (
            "users",
            unique,
            USERS.to_string(),
            "email",
            "string().not_null()",
            "string().not_null().unique_key()",
        ),
        (
            "items",
            prices.to_string(),
            prices.replace(
                "max_digits: 10, decimal_places: 2",
                "max_digits: 12, decimal_places: 3",
            ),
            "price",
            "decimal_len(12, 3).not_null()",
            "decimal_len(10, 2).not_null()",
        ),
        (
            "users",
            USERS.replace(
                "username: text [required]",
                "username: text [required, max_length: 30]",
            ),
            USERS.to_string(),
            "username",
            "string().not_null()",
            "string_len(30).not_null()",
        ),
    ];
    for (table, before, after, column, now, was) in cases {
        let (up, down) = altered(table, &before, &after, true, engine);
        let statement = |definition: &str| {
            format!(".modify_column(ColumnDef::new(Alias::new(\"{column}\")).{definition})")
        };
        assert!(up.contains(&statement(now)), "{now}: {up}");
        assert!(down.contains(&statement(was)), "{was}: {down}");
        // A uniqueness lost is dropped apart, before the column is redefined.
        let expected = |from: &str, to: &str| {
            let lost = from.contains(".unique_key()") && !to.contains(".unique_key()");
            lost.then(|| format!("drop unique {column}"))
                .into_iter()
                .chain([format!("modify column {column}")])
                .collect::<Vec<_>>()
        };
        assert_eq!(steps(&up), expected(was, now), "{up}");
        // Required again: its empty rows are filled first.
        let required_again = now.contains(".null()") && !was.contains(".null()");
        let back: Vec<String> = required_again
            .then(|| format!("fill empty {table} {column}"))
            .into_iter()
            .chain(expected(now, was))
            .collect();
        assert_eq!(steps(&down), back, "{down}");
        for body in [&up, &down] {
            assert!(body.contains(SQLITE_CANNOT_MODIFY), "{body}");
            assert!(
                body.contains("runique_cli::migration::runtime::rebuild_table("),
                "{body}"
            );
        }
    }
}
on_every_engine!(a_redefined_column_is_written_with_its_new_definition_and_its_old_one_back);

// A column added, dropped or renamed is the statement of that action alone.
// The way back of a dropped column brings its whole definition back; required
// without a default, it is filled before it is required.
fn a_column_added_dropped_or_renamed_is_one_statement_and_its_inverse(engine: &TestEngine) {
    let renamed = USERS.replace(
        "email: text [required]",
        r#"contact: text [required, changed_from: "email"]"#,
    );
    let dropped = USERS.replace("email: text [required], ", "");
    let mut cases = vec![
        (
            USERS.to_string(),
            USERS_BIO.to_string(),
            strings(&["add column bio"]),
            strings(&["drop column bio"]),
            r#".add_column(ColumnDef::new(Alias::new("bio")).string().null())"#,
            r#"runtime::drop_column(manager, "users", "bio")"#,
        ),
        (
            USERS.to_string(),
            dropped.clone(),
            strings(&["drop column email"]),
            strings(&[
                "add column email",
                "fill empty users email",
                "modify column email",
            ]),
            r#"runtime::drop_column(manager, "users", "email")"#,
            r#".add_column(ColumnDef::new(Alias::new("email")).string().null())"#,
        ),
        (
            USERS.to_string(),
            renamed,
            strings(&["rename column email contact"]),
            strings(&["rename column contact email"]),
            r#".rename_column(Alias::new("email"), Alias::new("contact"))"#,
            r#".rename_column(Alias::new("contact"), Alias::new("email"))"#,
        ),
    ];
    // A column that is dropped and defined as it was: its way back is its
    // whole definition.
    cases.push((
        USERS.replace("email: text [required]", "email: text [required, max_length: 90, unique, default: \"a@b\"]"),
        dropped,
        strings(&["drop column email"]),
        // SQLite, which refuses the uniqueness there, has its own.
        strings(&["add column email", "add column email"]),
        r#"runtime::drop_column(manager, "users", "email")"#,
        r#".add_column(ColumnDef::new(Alias::new("email")).string_len(90).not_null().unique_key().default("a@b"))"#,
    ));
    for (before, after, up_steps, down_steps, up_text, down_text) in cases {
        let (up, down) = altered("users", &before, &after, true, engine);
        assert_eq!(steps(&up), up_steps, "{up}");
        assert_eq!(steps(&down), down_steps, "{down}");
        assert!(up.contains(up_text), "{up_text} in {up}");
        assert!(down.contains(down_text), "{down_text} in {down}");
    }
}
on_every_engine!(a_column_added_dropped_or_renamed_is_one_statement_and_its_inverse);

// A column whose type changes is cast under PostgreSQL, the rest of it set
// after, taken whole under MySQL and rebuilt under SQLite; its way back is
// the same, the other way.
fn a_type_change_is_migrated_both_ways(engine: &TestEngine) {
    let before = r#"model! { Item, table: "items", pk: id => i32, { n: int [required], } }"#;
    let (up, down) = altered(
        "items",
        before,
        &before.replace("int [", "bigint ["),
        true,
        engine,
    );
    for (body, former, method, name) in [
        (&up, "integer()", "big_integer()", "bigint"),
        (&down, "big_integer()", "integer()", "integer"),
    ] {
        assert_eq!(steps(body), ["modify column n"; 4], "{body}");
        for written in [
            format!(
                r#".modify_column(ColumnDef::new(Alias::new("n")).{former}.default(Option::<String>::None))"#
            ),
            format!(
                r#".modify_column(ColumnDef::new(Alias::new("n")).{method}.using(Expr::col(Alias::new("n")).cast_as(Alias::new("{name}"))))"#
            ),
            r#".modify_column(ColumnDef::new(Alias::new("n")).not_null())"#.to_string(),
            format!(r#".modify_column(ColumnDef::new(Alias::new("n")).{method}.not_null())"#),
            format!(r#"vec![ColumnDef::new(Alias::new("n")).{method}.not_null().to_owned()]"#),
        ] {
            assert!(body.contains(&written), "{written} in {body}");
        }
        assert!(!body.contains("WARNING"), "{body}");
    }
}
on_every_engine!(a_type_change_is_migrated_both_ways);

// ── Indexes and keys ─────────────────────────────────────────────────────────

const POSTS_PLAIN: &str = r#"model! { Post, table: "posts", pk: id => i32, { title: text [required], author_id: int [required], } }"#;

fn posts_with(meta: &str, relations: &str) -> String {
    format!(
        r#"model! {{ Post, table: "posts", pk: id => i32, {{ title: text [required], author_id: int [required], }}{relations}{meta} }}"#
    )
}

/// An index of `posts`, as the file writes it.
fn index_statement(name: &str, columns: &[&str], unique: bool) -> String {
    let columns: String = columns
        .iter()
        .map(|column| format!("                    .col(Alias::new(\"{column}\"))\n"))
        .collect();
    let unique = if unique {
        "                    .unique()\n"
    } else {
        ""
    };
    format!(
        "                Index::create()\n                    .name(\"{name}\")\n                    .table(Alias::new(\"posts\"))\n{columns}{unique}                    .to_owned(),\n"
    )
}

// An index created is dropped by its way back, and one dropped is created
// again with its columns and its uniqueness. The name tells the columns.
fn an_index_is_created_and_dropped_with_its_way_back(engine: &TestEngine) {
    let simple = posts_with(", meta: { indexes: [(title)] }", "");
    let pair = posts_with(", meta: { indexes: [(title, author_id)] }", "");
    let unique = posts_with(", meta: { unique_together: [(title, author_id)] }", "");
    let cases = [
        (&simple, "idx_posts_title", vec!["title"], false),
        (
            &pair,
            "idx_posts_title_author_id",
            vec!["title", "author_id"],
            false,
        ),
        (
            &unique,
            "posts_title_author_id_uniq",
            vec!["title", "author_id"],
            true,
        ),
    ];
    for (model, name, columns, is_unique) in cases {
        let statement = index_statement(name, &columns, is_unique);
        let create = [format!("add index {name}")];
        let drop = [format!("drop index {name}")];

        let (up, down) = altered("posts", POSTS_PLAIN, model, false, engine);
        assert!(up.contains(&statement), "{statement} in {up}");
        assert_eq!((steps(&up), steps(&down)), (create.to_vec(), drop.to_vec()));
        assert!(
            down.contains(&format!(
                "runtime::drop_index(manager, \"posts\", \"{name}\")"
            )),
            "{down}"
        );
        assert_eq!(up.contains(".unique()"), is_unique);

        let (up, down) = altered("posts", model, POSTS_PLAIN, false, engine);
        assert_eq!((steps(&up), steps(&down)), (drop.to_vec(), create.to_vec()));
        assert!(down.contains(&statement), "{statement} in {down}");
    }
}
on_every_engine!(an_index_is_created_and_dropped_with_its_way_back);

// A name given by the model says nothing of the columns nor the uniqueness:
// a change of either under the same name drops the index and creates it again.
fn an_index_redefined_under_its_given_name_is_created_again(engine: &TestEngine) {
    let one = posts_with(r#", meta: { indexes: [(title) as "posts_key"] }"#, "");
    let two = posts_with(
        r#", meta: { indexes: [(title, author_id) as "posts_key"] }"#,
        "",
    );
    let unique = posts_with(
        r#", meta: { unique_together: [(title) as "posts_key"] }"#,
        "",
    );
    let again = ["drop index posts_key", "add index posts_key"];
    let first = index_statement("posts_key", &["title"], false);
    for (after, columns, is_unique) in [
        (&two, vec!["title", "author_id"], false),
        (&unique, vec!["title"], true),
    ] {
        let (up, down) = altered("posts", &one, after, false, engine);
        assert_eq!(
            (steps(&up), steps(&down)),
            (
                again.map(String::from).to_vec(),
                again.map(String::from).to_vec()
            )
        );
        let now = index_statement("posts_key", &columns, is_unique);
        assert!(up.contains(&now), "{now} in {up}");
        assert!(down.contains(&first), "{first} in {down}");
    }
}
on_every_engine!(an_index_redefined_under_its_given_name_is_created_again);

// A name given to an index that had the built one only renames it.
fn an_index_given_a_name_is_renamed(engine: &TestEngine) {
    let built = posts_with(", meta: { indexes: [(title)] }", "");
    let given = posts_with(r#", meta: { indexes: [(title) as "posts_by_title"] }"#, "");
    let (up, _) = altered("posts", &built, &given, false, engine);
    assert!(
        up.contains(&index_statement("posts_by_title", &["title"], false)),
        "{up}"
    );
    assert!(
        up.contains("runtime::drop_index(manager, \"posts\", \"idx_posts_title\")"),
        "{up}"
    );
}
on_every_engine!(an_index_given_a_name_is_renamed);

// A key dropped goes before its own index, and comes back after it.
fn a_key_dropped_is_added_again_by_its_way_back(engine: &TestEngine) {
    let dir = TempDir::new();
    let with_key = posts_with(
        "",
        r#", relations: { belongs_to: users via author_id [set_default, restrict] }"#,
    );
    let (entities, path) = applied_models(&dir, &[("users", USERS), ("post", &with_key)], engine);
    write_and_run(&entities, &path, &[("post", POSTS_PLAIN)], true, engine);

    let alter = migration(&path, "alter_posts_table");
    let (up, down) = up_and_down(&alter);
    assert_eq!(
        steps(up),
        [
            "drop key posts_author_id_users_fkey",
            "drop index idx_posts_author_id"
        ]
    );
    assert_eq!(
        steps(down),
        [
            "add index idx_posts_author_id",
            "add key posts_author_id_users_fkey"
        ]
    );
    assert!(
        up.contains(r#".name("posts_author_id_users_fkey")"#),
        "{up}"
    );
    assert!(
        down.contains("                .on_delete(ForeignKeyAction::SetDefault)\n                .on_update(ForeignKeyAction::Restrict)\n"),
        "{down}"
    );
}
on_every_engine!(a_key_dropped_is_added_again_by_its_way_back);

// The name given to a key is the one the database gets, whatever the length
// of the built one; the snapshot keeps it, so the next run has nothing to do.
fn a_key_is_created_under_the_name_it_is_given(engine: &TestEngine) {
    let dir = TempDir::new();
    // The built name of the key is too long, the one of its index just fits.
    let table = "t".repeat(49);
    let named = format!(
        r#"model! {{ Post, table: "{table}", pk: id => i32, {{ author_id: int [required] }}, relations: {{ belongs_to: users via author_id [cascade] as "posts_authorId_fkey" }} }}"#
    );
    let models = [("users", USERS), ("post", named.as_str())];
    let (entities, path) = applied_models(&dir, &models, engine);
    let create = migration(&path, &format!("create_{table}_table"));
    assert!(
        create.contains(r#".name("posts_authorId_fkey")"#),
        "{create}"
    );
    assert!(!create.contains("_users_fkey"), "{create}");

    let before = written(&path);
    write_and_run(&entities, &path, &models, false, engine);
    assert_eq!(written(&path), before);
}
on_every_engine!(a_key_is_created_under_the_name_it_is_given);

// Giving a key a name, changing it or taking it back renames the key, both
// ways, and needs no `--force`.
fn a_key_given_another_name_is_renamed(engine: &TestEngine) {
    let built = "posts_author_id_users_fkey";
    let model = |name: &str| {
        posts_with(
            "",
            &format!(", relations: {{ belongs_to: users via author_id [cascade]{name} }}"),
        )
    };
    for (before, after, old, new) in [
        ("", r#" as "by_author""#, built, "by_author"),
        (
            r#" as "by_author""#,
            r#" as "by_writer""#,
            "by_author",
            "by_writer",
        ),
        (r#" as "by_author""#, "", "by_author", built),
    ] {
        let dir = TempDir::new();
        let (entities, path) =
            applied_models(&dir, &[("users", USERS), ("post", &model(before))], engine);
        write_and_run(&entities, &path, &[("post", &model(after))], false, engine);
        let (up, down) = both(&migration(&path, "alter_posts_table"));
        assert_eq!(up, [format!("rename key {old} {new}")]);
        assert_eq!(down, [format!("rename key {new} {old}")]);
    }
}
on_every_engine!(a_key_given_another_name_is_renamed);

// A given name holds no table name: renaming the table leaves it alone.
fn a_named_key_keeps_its_name_when_its_table_is_renamed(engine: &TestEngine) {
    let dir = TempDir::new();
    let model = |table: &str| {
        format!(
            r#"model! {{ Post, table: {table}, pk: id => i32, {{ author_id: int [required] }}, relations: {{ belongs_to: users via author_id [cascade] as "by_author" }} }}"#
        )
    };
    let (entities, path) = applied_models(
        &dir,
        &[("users", USERS), ("post", &model(r#""posts""#))],
        engine,
    );
    let renamed = model(r#""articles", changed_from: "posts""#);
    write_and_run(&entities, &path, &[("post", &renamed)], false, engine);
    let (up, _) = both(&migration(&path, "rename_articles_table"));
    assert_eq!(up[0], "rename table posts articles");
    assert!(up.iter().all(|step| !step.contains("key")), "{up:?}");
}
on_every_engine!(a_named_key_keeps_its_name_when_its_table_is_renamed);

// ── A primary key of several columns ─────────────────────────────────────────

fn day_stats(key: &str, more: &str) -> String {
    format!(
        r#"model! {{ DayStat, table: "day_stats", columns: camelCase, pk: ({key}), {{ day: date [required], guild_id: int [required], total: int [required]{more} }}, relations: {{ belongs_to: owner via guild_id [cascade] }} }}"#
    )
}

const GUILDS: &str =
    r#"model! { Owner, table: "guilds", pk: id => i32, { name: text [required] } }"#;

// The key is the table's, in the order the model gives; its first column
// needs no index of its own for the foreign key. The snapshot keeps it: the
// next run has nothing to do.
fn a_key_of_several_columns_is_created_and_read_back(engine: &TestEngine) {
    let dir = TempDir::new();
    let stats = day_stats("guild_id, day", "");
    let models = [("owner", GUILDS), ("day_stat", stats.as_str())];
    let (entities, path) = applied_models(&dir, &models, engine);
    let create = migration(&path, "create_day_stats_table");
    assert!(
        create.contains(
            r#".primary_key(Index::create().col(Alias::new("guildId")).col(Alias::new("day")))"#
        ),
        "{create}"
    );
    assert!(!create.contains("auto_increment"), "{create}");
    assert!(!create.contains("idx_day_stats"), "{create}");

    let before = written(&path);
    write_and_run(&entities, &path, &models, false, engine);
    assert_eq!(written(&path), before);

    // A change beside the key is migrated alone.
    let wider = day_stats("guild_id, day", ", note: text [nullable]");
    write_and_run(&entities, &path, &[("day_stat", &wider)], false, engine);
    let (up, _) = both(&migration(&path, "alter_day_stats_table"));
    assert_eq!(up, ["add column note"]);
}
on_every_engine!(a_key_of_several_columns_is_created_and_read_back);

// A foreign key on another column of the key has its index: the key's own
// starts with the first.
fn a_foreign_key_further_in_the_key_has_its_index(engine: &TestEngine) {
    let dir = TempDir::new();
    let stats = day_stats("day, guild_id", "");
    let (_, path) = applied_models(
        &dir,
        &[("owner", GUILDS), ("day_stat", stats.as_str())],
        engine,
    );
    let create = migration(&path, "create_day_stats_table");
    assert!(create.contains("idx_day_stats_guildId"), "{create}");
}
on_every_engine!(a_foreign_key_further_in_the_key_has_its_index);

// Its columns, their order, or a column of its own instead: a primary key
// that changes is refused, forced or not, and nothing is written.
fn a_changed_key_of_several_columns_is_refused(engine: &TestEngine) {
    for (key, now) in [
        ("day, guild_id", "day (Date), guildId (Integer)"),
        (
            "guild_id, day, total",
            "guildId (Integer), day (Date), total (Integer)",
        ),
        ("", "id (Integer)"),
    ] {
        let dir = TempDir::new();
        let model = day_stats("guild_id, day", "");
        let (entities, path) =
            applied_models(&dir, &[("owner", GUILDS), ("day_stat", &model)], engine);
        let before = written(&path);
        let changed = match key {
            "" => model.replace("pk: (guild_id, day)", "pk: id => i32"),
            _ => day_stats(key, ""),
        };
        fs::write(format!("{entities}/day_stat.rs"), changed).unwrap();
        for force in [false, true] {
            let error = run_on(&entities, &path, force, engine).unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(
                    runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
                    &[&format!(
                        "  day_stats: guildId (Integer), day (Date) -> {now}"
                    )]
                )
            );
            assert_eq!(written(&path), before);
        }
    }
}
on_every_engine!(a_changed_key_of_several_columns_is_refused);

// ── A foreign key of several columns ─────────────────────────────────────────

/// A member, known by its guild and its user together: `user` is the field of
/// the second, `meta` what makes the group unique.
fn members(user: &str, meta: &str) -> String {
    format!(
        r#"model! {{ Member, table: "members", columns: camelCase, pk: id => i32, {{ guild_id: text [required], {user}: text [required] }}, meta: {{ {meta} }} }}"#
    )
}

const TOGETHER: &str = r#"unique_together: [(guild_id, user_id) as "members_key"]"#;

fn battles(relation: &str) -> String {
    format!(
        r#"model! {{ Battle, table: "battles", columns: camelCase, pk: id => i32, {{ guild_id: text [required], player_id: text [required] }}, relations: {{ {relation} }} }}"#
    )
}

const BATTLE_KEY: &str =
    "belongs_to: member via (guild_id, player_id) to (guild_id, user_id) [cascade, cascade]";

const TWO_COLUMNS: &str = r#".from(Alias::new("battles"), Alias::new("guildId"))
                            .from_col(Alias::new("playerId"))
                            .to(Alias::new("members"), Alias::new("guildId"))
                            .to_col(Alias::new("userId"))
                            .on_delete(ForeignKeyAction::Cascade)"#;

// The key is in the table, each column beside the one it refers to, after the
// table it points to; the snapshot keeps it, so the next run has nothing to do.
fn a_key_of_several_columns_goes_with_its_table(engine: &TestEngine) {
    let dir = TempDir::new();
    let (member, battle) = (members("user_id", TOGETHER), battles(BATTLE_KEY));
    let models = [("battle", battle.as_str()), ("member", member.as_str())];
    let (entities, path) = applied_models(&dir, &models, engine);
    assert_eq!(
        written(&path),
        ["create_members_table", "create_battles_table"]
    );
    let create = migration(&path, "create_battles_table");
    assert!(create.contains(TWO_COLUMNS), "{create}");
    assert!(
        create.contains(r#".name("battles_guildId_playerId_members_fkey")"#),
        "{create}"
    );
    assert!(create.contains("idx_battles_guildId_playerId"), "{create}");

    let before = written(&path);
    write_and_run(&entities, &path, &models, false, engine);
    assert_eq!(written(&path), before);
}
on_every_engine!(a_key_of_several_columns_goes_with_its_table);

// Added to a table that stays, then taken away, with its way back each time.
fn a_key_of_several_columns_is_added_and_removed(engine: &TestEngine) {
    let dir = TempDir::new();
    let (without, with) = (battles(""), battles(BATTLE_KEY));
    let member = members("user_id", TOGETHER);
    let (entities, path) =
        applied_models(&dir, &[("member", &member), ("battle", &without)], engine);
    write_and_run(&entities, &path, &[("battle", &with)], true, engine);
    let added = migration(&path, "alter_battles_table");
    let (up, down) = both(&added);
    assert_eq!(
        up,
        [
            "add index idx_battles_guildId_playerId",
            "add key battles_guildId_playerId_members_fkey"
        ]
    );
    assert_eq!(
        down,
        [
            "drop key battles_guildId_playerId_members_fkey",
            "drop index idx_battles_guildId_playerId"
        ]
    );
    assert_eq!(
        added
            .matches(r#".from_col(Alias::new("playerId"))"#)
            .count(),
        2
    );
    assert_eq!(added.matches(r#".to_col(Alias::new("userId"))"#).count(), 2);

    let dir = TempDir::new();
    let (entities, path) = applied_models(&dir, &[("member", &member), ("battle", &with)], engine);
    write_and_run(&entities, &path, &[("battle", &without)], true, engine);
    let (back_up, back_down) = both(&migration(&path, "alter_battles_table"));
    assert_eq!((back_up, back_down), (down, up));
}
on_every_engine!(a_key_of_several_columns_is_added_and_removed);

// The primary key of several fields is what a key of several refers to.
fn a_key_may_refer_to_a_primary_key_of_several_columns(engine: &TestEngine) {
    let dir = TempDir::new();
    let member = members("user_id", "").replace("pk: id => i32", "pk: (guild_id, user_id)");
    let (_, path) = applied_models(
        &dir,
        &[("member", &member), ("battle", &battles(BATTLE_KEY))],
        engine,
    );
    let create = migration(&path, "create_battles_table");
    assert!(create.contains(TWO_COLUMNS), "{create}");
}
on_every_engine!(a_key_may_refer_to_a_primary_key_of_several_columns);

// A table that points to a group of its own takes its key once the index of
// the group is there, except on SQLite, which takes it with the table. With
// a primary key, the group is there with the table.
fn a_key_to_a_group_of_its_own_table_comes_after_its_index(engine: &TestEngine) {
    let node = |pk: &str, meta: &str| {
        format!(
            r#"model! {{ Node, table: "nodes", pk: {pk}, {{ tree: int [required], number: int [required], parent: int [nullable] }}, relations: {{ belongs_to: node via (tree, parent) to (tree, number) [cascade] }}, meta: {{ {meta} }} }}"#
        )
    };
    for (pk, meta, up_steps, down_steps) in [
        (
            "id => i32",
            r#"unique_together: [(tree, number) as "nodes_key"]"#,
            vec![
                "create table nodes",
                "add index nodes_key",
                "add index idx_nodes_tree_parent",
                "add cycle key nodes_tree_parent_nodes_fkey",
            ],
            vec![
                "drop cycle key nodes_tree_parent_nodes_fkey",
                "drop table nodes",
            ],
        ),
        (
            "(tree, number)",
            "",
            vec!["create table nodes", "add index idx_nodes_tree_parent"],
            vec!["drop table nodes"],
        ),
    ] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        write_and_run(
            &entities,
            &path,
            &[("node", &node(pk, meta))],
            false,
            engine,
        );
        let (up, down) = both(&migration(&path, "create_nodes_table"));
        assert_eq!((up, down), (strings(&up_steps), strings(&down_steps)));
    }
}
on_every_engine!(a_key_to_a_group_of_its_own_table_comes_after_its_index);

// The database follows a renamed column in the keys that point to it: the
// key is neither removed nor added.
fn a_key_follows_the_renamed_columns_of_its_target(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(
        &dir,
        &[
            ("member", &members("user_id", TOGETHER)),
            ("battle", &battles(BATTLE_KEY)),
        ],
        engine,
    );
    let renamed = members("person_id", &TOGETHER.replace("user_id", "person_id")).replace(
        "person_id: text [",
        r#"person_id: text [changed_from: "userId", "#,
    );
    let key = BATTLE_KEY.replace("(guild_id, user_id)", "(guild_id, person_id)");
    write_and_run(
        &entities,
        &path,
        &[("member", &renamed), ("battle", &battles(&key))],
        false,
        engine,
    );
    let (up, _) = both(&migration(&path, "alter_members_table"));
    assert_eq!(up, ["rename column userId personId"]);
    assert!(!written(&path).contains(&"alter_battles_table".to_string()));
}
on_every_engine!(a_key_follows_the_renamed_columns_of_its_target);

// A model that names what its target doesn't have, or doesn't keep unique
// together, in that order, is refused before anything is written.
fn a_key_to_columns_that_name_no_row_is_refused(engine: &TestEngine) {
    use runique_i18n::keys::cli::makemigrations::error;
    let key = BATTLE_KEY;
    let not_unique = |to: &str| {
        tf(
            error::BELONGS_TO_COLUMNS_NOT_UNIQUE,
            &["battles", "member", "(guildId, playerId)", to, "member"],
        )
    };
    for (relation, meta, expected) in [
        (
            key.replace("user_id)", "nobody)"),
            TOGETHER,
            tf(
                error::BELONGS_TO_COLUMN_UNKNOWN,
                &[
                    "battles",
                    "member",
                    "(guildId, playerId)",
                    "member",
                    "nobody",
                ],
            ),
        ),
        (key.to_string(), "", not_unique("(guild_id, user_id)")),
        (
            key.to_string(),
            "indexes: [(guild_id, user_id)]",
            not_unique("(guild_id, user_id)"),
        ),
        (
            key.replace("(guild_id, user_id)", "(user_id, guild_id)"),
            TOGETHER,
            not_unique("(user_id, guild_id)"),
        ),
    ] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        let models = [
            ("member", members("user_id", meta)),
            ("battle", battles(&relation)),
        ];
        for (file, model) in &models {
            fs::write(format!("{entities}/{file}.rs"), model).unwrap();
        }
        let before = written(&path);
        let error = run_on(&entities, &path, true, engine).unwrap_err();
        assert_eq!(error.to_string(), expected);
        assert_eq!(written(&path), before);
    }
}
on_every_engine!(a_key_to_columns_that_name_no_row_is_refused);

// The files of two tables that change run by their names: a group made
// unique, or no more, in the same run as a key that needs it would stop the
// migration halfway. It is refused, forced or not; one after the other, the
// two go through.
fn a_group_and_the_key_that_needs_it_change_one_after_the_other(engine: &TestEngine) {
    use runique_i18n::keys::cli::makemigrations::error;
    let (group, no_group) = (members("user_id", TOGETHER), members("user_id", ""));
    let (key, no_key) = (battles(BATTLE_KEY), battles(""));
    let both_at_once = |before: [&String; 2], after: [&String; 2], step: [(&str, &String); 2]| {
        let dir = TempDir::new();
        let (entities, path) = applied_models(
            &dir,
            &[("member", before[0]), ("battle", before[1])],
            engine,
        );
        let files = written(&path);
        for (file, model) in [("member", after[0]), ("battle", after[1])] {
            fs::write(format!("{entities}/{file}.rs"), model).unwrap();
        }
        let error = run_on(&entities, &path, true, engine).unwrap_err();
        assert_eq!(written(&path), files);

        // The other table as it was, then as it is.
        let unchanged = if step[0].0 == "member" {
            before[1]
        } else {
            before[0]
        };
        fs::write(format!("{entities}/{}.rs", step[1].0), unchanged).unwrap();
        for (file, model) in step {
            write_and_run(&entities, &path, &[(file, model)], true, engine);
            applied(&entities, &path, engine);
        }
        assert_eq!(written(&path).len(), files.len() + 2);
        error.to_string()
    };
    assert_eq!(
        both_at_once(
            [&no_group, &no_key],
            [&group, &key],
            [("member", &group), ("battle", &key)]
        ),
        tf(
            error::KEY_COLUMNS_NOT_UNIQUE_YET,
            &["battles", "(guildId, userId)", "members", "members"]
        )
    );
    assert_eq!(
        both_at_once(
            [&group, &key],
            [&no_group, &no_key],
            [("battle", &no_key), ("member", &no_group)]
        ),
        tf(
            error::KEY_COLUMNS_STILL_USED,
            &["battles", "(guildId, userId)", "members"]
        )
    );
}
on_every_engine!(a_group_and_the_key_that_needs_it_change_one_after_the_other);

// ── Keys between new tables ──────────────────────────────────────────────────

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

// ── The order of the tables ──────────────────────────────────────────────────

fn plain(table: &str, extra: &str) -> String {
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

// ── A table dropped ──────────────────────────────────────────────────────────

const CHILD_WITH_ENUM: &str = r#"model! { Child, table: "child", pk: id => i32, enums: { Kind: [Big, Small] },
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

// ── Enums: the stages of a run, and what each engine runs ────────────────────

const BOOK_SHELF: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier] },
    { title: text [required], genre: choice [enum(Genre), required] } }"#;
const POEMS: &str = r#"model! { Poem, table: "poems", pk: id => i32, enums: { Style: [Ode, Epic] },
    { style: choice [enum(Style), required] } }"#;
const GONE: &str = r#"model! { Gone, table: "gone", pk: id => i32, enums: { Size: [Big, Small] },
    { size: choice [enum(Size), required] } }"#;
const FRESH: &str = r#"model! { Fresh, table: "fresh", pk: id => i32, enums: { Mood: [Happy, Sad] },
    { mood: choice [enum(Mood), required] } }"#;

/// What an enum file runs on `engine`: PostgreSQL has a type to keep, the
/// others have text.
fn on_postgres(engine: &TestEngine, steps: &[&str]) -> Vec<String> {
    match engine.engine {
        DatabaseEngine::PostgreSQL => strings(steps),
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => Vec::new(),
    }
}

// Every kind of file of a run, each in its place: the enums that are created,
// the enums that are renamed, the values added to an enum, the tables that
// are renamed, the tables, the values renamed in the rows of an enum kept as
// text, the tables that are dropped and the enums that go after them. Where
// the enum is an object of the database its values are renamed in it, with
// the ones it is given.
fn the_files_of_a_run_come_in_their_stages(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(
        &dir,
        &[
            ("books", BOOK_SHELF),
            ("poems", POEMS),
            ("gone", GONE),
            ("owner", OWNER),
        ],
        engine,
    );
    let before = written(&path).len();

    fs::remove_file(format!("{entities}/gone.rs")).unwrap();
    write_and_run(
        &entities,
        &path,
        &[
            (
                "books",
                &BOOK_SHELF.replace("Genre", "Category").replace(
                    "title: text [required],",
                    "title: text [required], note: text [nullable],",
                ),
            ),
            (
                "poems",
                &POEMS.replace(
                    "[Ode, Epic]",
                    r#"[Ballad [changed_from: "Ode"], Epic, Haiku]"#,
                ),
            ),
            ("fresh", FRESH),
            (
                "owner",
                &OWNER.replace(
                    r#"table: "owner","#,
                    r#"table: "keeper", changed_from: "owner","#,
                ),
            ),
        ],
        true,
        engine,
    );

    let files = written(&path)[before..].to_vec();
    let tables = [
        "rename_keeper_table",
        "create_fresh_table",
        "alter_books_table",
    ];
    let expected = match engine.engine {
        DatabaseEngine::PostgreSQL => [
            &[
                "create_mood_enum",
                "rename_category_enum",
                "extend_style_enum",
            ][..],
            &tables,
            &["drop_gone_table", "drop_size_enum"],
        ],
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => [
            &[
                "create_mood_enum",
                "rename_category_enum",
                "extend_style_enum",
            ][..],
            &tables,
            &["alter_style_enum", "drop_gone_table", "drop_size_enum"],
        ],
    };
    assert_eq!(files, expected.concat());
    let enum_file = |ending: &str| both(&migration(&path, ending));
    assert_eq!(
        enum_file("create_mood_enum"),
        (
            on_postgres(engine, &["create enum mood"]),
            on_postgres(engine, &["drop enum mood"])
        )
    );
    assert_eq!(
        enum_file("rename_category_enum"),
        (
            on_postgres(engine, &["rename enum genre category"]),
            on_postgres(engine, &["rename enum category genre"])
        )
    );
    let renamed = (
        strings(&["rename value style Ode Ballad"]),
        strings(&["rename value style Ballad Ode"]),
    );
    // A value that was added leaves on the way back, on every engine.
    let removed = strings(&["remove value style Haiku"]);
    match engine.engine {
        DatabaseEngine::PostgreSQL => assert_eq!(
            enum_file("extend_style_enum"),
            (
                [strings(&["add value style Haiku"]), renamed.0].concat(),
                [renamed.1, removed].concat()
            )
        ),
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => {
            assert_eq!(enum_file("extend_style_enum"), (vec![], removed));
            assert_eq!(enum_file("alter_style_enum"), renamed);
        }
    }
    assert_eq!(
        enum_file("drop_size_enum"),
        (
            on_postgres(engine, &["drop enum size"]),
            on_postgres(engine, &["create enum size"])
        )
    );
}
on_every_engine!(the_files_of_a_run_come_in_their_stages);

const BOOKS_OF_THREE: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier, Poesie] },
    { title: text [required], genre: choice [enum(Genre), required], genres: checkbox [enum(Genre)] } }"#;

// What the migrations of an enum hold for a value added, renamed or taken
// out, alone and together: added first, before the tables; then renamed, in
// the same file where the enum is an object of the database and after the
// tables where it is text; taken out last. `down` is that backwards, and
// takes the added value out on every engine. A value is renamed only when the model says so
// (`changed_from`); a value a column uses is taken out only when the model
// says which value its rows take. Merged, it is written on every engine, like
// a renamed one, with each place that holds it; its way back gives it back
// to the type on PostgreSQL.
fn the_values_of_an_enum_are_added_then_renamed_then_taken_out(engine: &TestEngine) {
    let places = r#"&[("books", "genre"), ("books_genres", "value")]"#;
    let rename = |from: &str, to: &str| format!(r#"rename value genre {from} {to}"#);
    let cases: [(&str, Vec<String>, Vec<String>); 4] = [
        (
            "[Roman, Policier, Poesie, Essai]",
            on_postgres(engine, &["add value genre Essai"]),
            strings(&["remove value genre Essai"]),
        ),
        (
            r#"[Novel [changed_from: "Roman"], Policier, Poesie]"#,
            vec![rename("Roman", "Novel")],
            vec![rename("Novel", "Roman")],
        ),
        (
            r#"[Roman [changed_from: "Poesie"], Policier]"#,
            strings(&["merge value genre Poesie Roman"]),
            on_postgres(engine, &["add value genre Poesie"]),
        ),
        (
            r#"[Novel [changed_from: "Roman"], Poesie [changed_from: "Policier"], Essai]"#,
            [
                on_postgres(engine, &["add value genre Essai"]),
                vec![rename("Roman", "Novel")],
                strings(&["merge value genre Policier Poesie"]),
            ]
            .concat(),
            [
                on_postgres(engine, &["add value genre Policier"]),
                vec![rename("Novel", "Roman")],
                strings(&["remove value genre Essai"]),
            ]
            .concat(),
        ),
    ];
    for (values, up_steps, down_steps) in cases {
        let dir = TempDir::new();
        let (entities, path) = applied_models(&dir, &[("book", BOOKS_OF_THREE)], engine);
        let after = BOOKS_OF_THREE.replace("[Roman, Policier, Poesie]", values);
        write_and_run(&entities, &path, &[("book", &after)], true, engine);

        // Its files in the order they run; their ways back, last first.
        let files: Vec<String> = ["extend_genre_enum", "alter_genre_enum"]
            .into_iter()
            .filter(|ending| written(&path).iter().any(|name| name == ending))
            .map(|ending| migration(&path, ending))
            .collect();
        assert_eq!(
            written(&path)
                .iter()
                .any(|name| name == "extend_genre_enum"),
            values.contains("Essai")
                || matches!(engine.engine, DatabaseEngine::PostgreSQL) && values.contains("Novel"),
            "{values}"
        );
        let up_found: Vec<String> = files.iter().flat_map(|file| both(file).0).collect();
        let down_found: Vec<String> = files.iter().rev().flat_map(|file| both(file).1).collect();
        assert_eq!(
            (up_found, down_found),
            (up_steps.clone(), down_steps),
            "{values}: {files:?}"
        );
        let up: String = files.iter().map(|file| up_and_down(file).0).collect();
        let down: String = files.iter().map(|file| up_and_down(file).1).collect();
        if up_steps.iter().any(|step| step.starts_with("rename")) {
            let rename_text = |from: &str, to: &str| {
                format!(
                    r#"runtime::rename_enum_value(manager, "genre", "{from}", "{to}", {places}).await?;"#
                )
            };
            assert!(up.contains(&rename_text("Roman", "Novel")), "{up}");
            assert!(down.contains(&rename_text("Novel", "Roman")), "{down}");
        }
        if values.contains("Essai") && matches!(engine.engine, DatabaseEngine::PostgreSQL) {
            assert!(
                up.contains(r#"runtime::add_enum_value(manager, "genre", "Essai").await?;"#),
                "{up}"
            );
        }
        if values.contains("Essai") {
            let former = r#"&["Roman", "Policier", "Poesie"]"#;
            assert!(
                down.contains(&format!(
                    r#"runtime::remove_enum_value(manager, self.name(), "genre", "Essai", {former}, {places}).await?;"#
                )),
                "{down}"
            );
        }
        if values.starts_with("[Roman [changed_from") {
            assert!(
                up.contains(&format!(
                    r#"runtime::merge_enum_value(manager, "genre", "Poesie", "Roman", {places}).await?;"#
                )),
                "{up}"
            );
        }
        if up_steps.is_empty() {
            assert!(up.contains("Nothing to run on this engine"), "{up}");
        }
    }
}
on_every_engine!(the_values_of_an_enum_are_added_then_renamed_then_taken_out);

// A column that becomes an enum, or stops being one, changes type like any
// other: its rows are cast, in its own direction. Entering needs the enum, created
// by its own file before the table's; leaving is followed by the file that
// drops it.
fn a_column_entering_or_leaving_an_enum_is_cast_both_ways(engine: &TestEngine) {
    let plain_column = r#"model! { Mug, table: "mug", pk: id => i32, { mood: text [required], } }"#;
    let enum_column_model = r#"model! { Mug, table: "mug", pk: id => i32, enums: { Mood: [Happy, Sad] }, { mood: choice [enum(Mood), required] } }"#;
    let to_enum = format!(
        "                        .modify_column({}.using(Expr::col(Alias::new(\"mood\")).cast_as(Alias::new(\"Mood\"))))\n",
        enum_column("mood", "")
    );
    let to_text = "                        .modify_column(ColumnDef::new(Alias::new(\"mood\")).string().using(Expr::col(Alias::new(\"mood\")).cast_as(Alias::new(\"text\"))))\n";

    let dir = TempDir::new();
    let (entities, path) = applied_models(&dir, &[("mug", plain_column)], engine);
    let before = written(&path).len();
    write_and_run(
        &entities,
        &path,
        &[("mug", enum_column_model)],
        true,
        engine,
    );
    assert_eq!(
        written(&path)[before..],
        ["create_mood_enum", "alter_mug_table"]
    );
    let entering = migration(&path, "alter_mug_table");
    let (up, down) = up_and_down(&entering);
    const CHANGED: &str = "modify column mood";
    assert_eq!(steps(up), [CHANGED; 4]);
    assert_eq!(steps(down), [CHANGED; 4]);
    assert!(up.contains(&to_enum), "{up}");
    assert!(down.contains(to_text), "{down}");
    assert!(up.contains(SQLITE_CANNOT_MODIFY) && down.contains(SQLITE_CANNOT_MODIFY));

    let dir = TempDir::new();
    let (entities, path) = applied_models(&dir, &[("mug", enum_column_model)], engine);
    let before = written(&path).len();
    write_and_run(&entities, &path, &[("mug", plain_column)], true, engine);
    // The cast comes before the type goes.
    assert_eq!(
        written(&path)[before..],
        ["alter_mug_table", "drop_mood_enum"]
    );
    let leaving = migration(&path, "alter_mug_table");
    let (up, down) = up_and_down(&leaving);
    assert_eq!(steps(up), [CHANGED; 4]);
    assert_eq!(steps(down), [CHANGED; 4]);
    assert!(up.contains(to_text), "{up}");
    assert!(down.contains(&to_enum), "{down}");
}
on_every_engine!(a_column_entering_or_leaving_an_enum_is_cast_both_ways);

// ── lib.rs and the head of a file ────────────────────────────────────────────

// `lib.rs` names the framework's migrations first, in their order, then every
// file of the run in the order it runs, each declared once as a module and
// once in `migrations()`. A file says which migration of its table it follows.
fn lib_names_the_framework_first_and_each_file_once_in_run_order(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(
        &dir,
        &[("owner", OWNER), ("child", CHILD_WITH_ENUM)],
        engine,
    );
    write_and_run(
        &entities,
        &path,
        &[
            (
                "owner",
                &OWNER.replace(
                    "name: text [required],",
                    "name: text [required], city: text [nullable],",
                ),
            ),
            ("fresh", FRESH),
        ],
        false,
        engine,
    );

    let lib = fs::read_to_string(lib_path(&path)).unwrap();
    let modules = lib_modules(&path).unwrap();
    assert_eq!(modules.len(), 6, "{modules:?}");
    let registered: Vec<&str> = lib
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Box::new("))
        .collect();
    let framework = [
        "migrations_table::EihwazUsersMigration)",
        "migrations_table::EihwazSessionsMigration)",
        "migrations_table::AdminTableMigration)",
        "migrations_table::EihwazHistoryMigration)",
        "migrations_table::EihwazResetTokensMigration)",
        "migrations_table::EihwazIndexesMigration)",
        "runique_cli::table_runique::eihwaz_migration::EihwazMigrationMigration)",
    ];
    let modules_registered: Vec<String> = modules
        .iter()
        .map(|module| format!("{module}::Migration),"))
        .collect();
    let expected: Vec<&str> = framework
        .iter()
        .copied()
        .chain(modules_registered.iter().map(String::as_str))
        .map(|call| call.trim_end_matches(','))
        .collect();
    assert_eq!(
        registered
            .iter()
            .map(|call| call.trim_end_matches(','))
            .collect::<Vec<_>>(),
        expected,
        "{lib}"
    );
    for module in &modules {
        assert_eq!(lib.matches(&format!("mod {module};")).count(), 1, "{lib}");
        assert!(path_exists(&path, module), "{module}");
    }
    assert_eq!(lib.matches("\nmod ").count(), modules.len(), "{lib}");

    let create_owner = modules
        .iter()
        .find(|m| m.ends_with("create_owner_table"))
        .unwrap();
    let altered = migration(&path, "alter_owner_table");
    assert_eq!(
        altered.lines().take(2).collect::<Vec<_>>(),
        [
            WAIT_MIGRATION.to_string(),
            format!("{FROM_MIGRATION}{create_owner}")
        ]
    );
    let created = migration(&path, "create_fresh_table");
    assert_eq!(
        created.lines().take(2).collect::<Vec<_>>(),
        [WAIT_MIGRATION, "// runique: from none"]
    );
    assert!(!altered.contains(RENAMED_TABLE) && !created.contains(RENAMED_TABLE));
}
on_every_engine!(lib_names_the_framework_first_and_each_file_once_in_run_order);

fn path_exists(path: &str, module: &str) -> bool {
    Path::new(&format!("{path}/{module}.rs")).is_file()
}

// ── Blocks that extend a table of the framework ──────────────────────────────

const PROFILE_BEFORE: &str =
    r#"extend! { table: "eihwaz_users", fields: { bio: text, website: url } }"#;
const PROFILE_AFTER: &str =
    r#"extend! { table: "eihwaz_users", fields: { bio: text [max_length: 80], nickname: text } }"#;

// A block is an alteration of the table it extends: the column it gains,
// the one it redefines and the one it loses, in the places of any other
// alteration, and undone backwards; it has its own file, named `extend_`.
fn an_extension_alters_the_table_of_the_framework_like_a_model(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE_BEFORE)], engine);
    fs::write(format!("{entities}/profile.rs"), PROFILE_AFTER).unwrap();
    fs::write(format!("{entities}/team.rs"), TEAM).unwrap();
    run_on(&entities, &path, true, engine).unwrap();

    let file = migration(&path, "extend_eihwaz_users_table");
    let (up, down) = up_and_down(&file);
    assert_eq!(
        steps(up),
        [
            "modify column bio",
            "add column nickname",
            "drop column website"
        ]
    );
    assert_eq!(
        steps(down),
        [
            "add column website",
            "fill empty eihwaz_users website",
            "modify column website",
            "drop column nickname",
            "modify column bio"
        ]
    );
    assert!(
        up.contains(
            r#".modify_column(ColumnDef::new(Alias::new("bio")).string_len(80).not_null())"#
        ),
        "{up}"
    );
    assert!(
        down.contains(r#".modify_column(ColumnDef::new(Alias::new("bio")).string().not_null())"#),
        "{down}"
    );
    assert!(
        up.contains(r#".add_column(ColumnDef::new(Alias::new("nickname")).string().not_null())"#),
        "{up}"
    );
    assert!(
        down.contains(r#".add_column(ColumnDef::new(Alias::new("website")).string().null())"#),
        "{down}"
    );
    assert_eq!(
        file.lines().take(2).collect::<Vec<_>>(),
        [WAIT_MIGRATION, "// runique: from none"]
    );

    let team = migration(&path, "extend_eihwaz_groupes_table");
    assert_eq!(
        both(&team),
        (
            strings(&["add column motto"]),
            strings(&["drop column motto"])
        )
    );
    assert_eq!(written(&path).len(), 2, "{:?}", written(&path));
}
on_every_engine!(an_extension_alters_the_table_of_the_framework_like_a_model);

// ── A table on pause ─────────────────────────────────────────────────────────

// A model put on pause (`managed: false`) has no file of any kind: no table,
// and not the enum it declares either. Its neighbours are migrated as usual.
fn a_paused_model_has_no_file_not_even_for_its_enum(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    let paused = format!(
        "{}, meta: {{ managed: false }} }}",
        BOOKS.strip_suffix(" }").unwrap()
    );
    write_and_run(&entities, &path, &[("book", &paused)], false, engine);
    run_on(&entities, &path, true, engine).unwrap();

    assert!(written(&path).is_empty(), "{:?}", written(&path));
    let migrations: Vec<String> = fs::read_dir(&path)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
        .filter(|name| name.starts_with('m') && name.ends_with(".rs"))
        .collect();
    assert!(migrations.is_empty(), "{migrations:?}");

    write_and_run(&entities, &path, &[("post", POSTS)], false, engine);
    assert_eq!(written(&path), ["create_posts_table"]);
}
on_every_engine!(a_paused_model_has_no_file_not_even_for_its_enum);
