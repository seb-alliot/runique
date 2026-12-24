use crate::migration::tests::*;

// ── `array(text)`, `array(i32)`, `array(timestamp)` and the array of an enum ──

const GUILD: &str = r#"
use runique::prelude::*;
model! {
    Guild,
    table: "guilds",
    pk: id => i32,
    {
        role_ids: array(text) [nullable, default: []],
        emojis: array(text) [default: ["👍", "a \"b\""]],
        days: array(i32) [nullable, default: [150, -100]],
        levels: array(i32) [nullable],
        reminders: array(timestamp) [nullable, default: ["2026-01-31T14:30:00"]],
        closings: array(timestamp) [nullable],
    }
}
"#;

#[test]
fn an_array_is_written_with_what_it_holds_and_its_default() {
    let file = generate_create_file(&parse_model(GUILD));
    for column in [
        r#"ColumnDef::new(Alias::new("role_ids")).array(ColumnType::Text).null().default("{}")"#,
        r#"ColumnDef::new(Alias::new("days")).array(ColumnType::Integer).null().default("{150,-100}")"#,
        r#"ColumnDef::new(Alias::new("levels")).array(ColumnType::Integer).null()"#,
        r#"ColumnDef::new(Alias::new("reminders")).array(ColumnType::DateTime).null().default("{\"2026-01-31T14:30:00\"}")"#,
        r#"ColumnDef::new(Alias::new("closings")).array(ColumnType::DateTime).null()"#,
    ] {
        assert!(file.contains(column), "{column}\n{file}");
    }
}

#[test]
fn an_array_is_read_back_from_its_snapshot() {
    let schema = parse_model(GUILD);
    let read = parse_seaorm_source(&generate_snapshot_file(&schema)).unwrap();
    assert_eq!(col(&read, "emojis").col_type, ColumnType::TextArray);
    assert_eq!(col(&read, "levels").col_type, ColumnType::IntegerArray);
    assert_eq!(col(&read, "reminders").col_type, ColumnType::DateTimeArray);
    assert_eq!(col(&read, "closings").col_type, ColumnType::DateTimeArray);
    let diff = compare(&read, &schema);
    assert!(diff.is_empty(), "{diff:?}");
}

const RULE: &str = r#"
use runique::prelude::*;
model! {
    Rule,
    table: "rules",
    pk: id => i32,
    enums: { Sanction as "Sanction": [Ban = "BAN", Kick = "KICK"] },
    {
        actions: array(Sanction) [nullable, default: ["BAN"]],
        first: choice [enum(Sanction), required],
    }
}
"#;

const SANCTION: &str = r#"ColumnType::Enum { name: Alias::new("\"Sanction\"").into_iden(), variants: vec![Alias::new("BAN").into_iden(), Alias::new("KICK").into_iden()] }"#;

#[test]
fn the_array_of_an_enum_is_written_with_its_type_and_its_default() {
    let file = generate_create_file(&parse_model(RULE));
    let column = format!(
        r#"ColumnDef::new_with_type(Alias::new("actions"), ColumnType::Array(sea_query::RcOrArc::new({SANCTION}))).null().default("{{\"BAN\"}}")"#
    );
    assert!(file.contains(&column), "{column}\n{file}");
}

#[test]
fn the_array_of_an_enum_is_read_back_from_its_snapshot() {
    let schema = parse_model(RULE);
    let read = parse_seaorm_source(&generate_snapshot_file(&schema)).unwrap();
    let (actions, first) = (col(&read, "actions"), col(&read, "first"));
    assert_eq!(actions.col_type, ColumnType::EnumArray);
    assert_eq!(first.col_type, ColumnType::String);
    for column in [actions, first] {
        assert_eq!(column.enum_name.as_deref(), Some("\"Sanction\""));
        assert_eq!(column.enum_string_values, ["BAN", "KICK"]);
    }
    let diff = compare(&read, &schema);
    assert!(diff.is_empty(), "{diff:?}");
}
