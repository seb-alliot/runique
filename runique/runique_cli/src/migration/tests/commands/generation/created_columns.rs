//! Columns of a created table.
use super::{
    super::*,
    statement_steps::{applied_models, both, steps, write_and_run},
};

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
pub(super) fn enum_column(name: &str, tail: &str) -> String {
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
