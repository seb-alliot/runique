use crate::migration::tests::*;

// ── `array(text)` and `array(i32)` ──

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
    let diff = compare(&read, &schema);
    assert!(diff.is_empty(), "{diff:?}");
}
