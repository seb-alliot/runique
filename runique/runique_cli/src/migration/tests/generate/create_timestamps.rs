use crate::migration::tests::*;

// ── CREATE TABLE: timestamps per engine ──

const TS_MODEL: &str = r#"
use runique::prelude::*;
model! {
    Event,
    table: "event",
    pk: id => Pk,
    {
        created_at: datetime [auto_now],
        updated_at: datetime [auto_now_update],
    }
}
"#;

#[test]
fn auto_now_columns_default_to_current_timestamp() {
    let schema = parse_model(TS_MODEL);
    assert!(col(&schema, "created_at").has_default_now);
    assert!(col(&schema, "updated_at").has_default_now);
    let sql = generate_create_file(&schema);
    assert!(sql.contains(".default(Expr::current_timestamp())"), "{sql}");
}

#[test]
fn a_column_name_alone_decides_nothing() {
    let schema = parse_model(
        r#"model! { E, table: "e", pk: id => i32, {
            created_at: datetime [nullable],
            cache_key: text,
        } }"#,
    );
    assert!(!col(&schema, "created_at").has_default_now);
    assert!(!col(&schema, "cache_key").ignored);
    let sql = generate_create_file(&schema);
    assert!(!sql.contains("current_timestamp"), "{sql}");
}

// `updated_at` is the entity's job (`[auto_now_update]` → `before_save`, the
// same on every engine): the migration adds no trigger, function or
// `ON UPDATE` clause, and no raw SQL at all.
#[test]
fn updated_at_is_left_to_the_entity() {
    let sql = generate_create_file(&parse_model(TS_MODEL));
    for raw in [
        "TRIGGER",
        "plpgsql",
        "ON UPDATE CURRENT_TIMESTAMP",
        "execute_unprepared",
    ] {
        assert!(!sql.contains(raw), "{raw}:\n{sql}");
    }
}

// Its entity field is a `DateTime<Utc>`: an automatic date does not turn a
// `timestamp_tz` into a plain date-time column.
#[test]
fn an_automatic_date_keeps_the_time_zone_of_a_timestamp_tz() {
    let schema = parse_model(
        r#"model! { E, table: "e", pk: id => i32, {
            made: timestamp [auto_now],
            seen: timestamp [auto_now_update],
            made_tz: timestamp_tz [auto_now],
            seen_tz: timestamp_tz [auto_now_update],
        } }"#,
    );
    for name in ["made", "seen"] {
        assert_eq!(col(&schema, name).col_type, ColumnType::DateTime, "{name}");
    }
    for name in ["made_tz", "seen_tz"] {
        assert_eq!(
            col(&schema, name).col_type,
            ColumnType::TimestampWithTimeZone,
            "{name}"
        );
        assert!(col(&schema, name).has_default_now, "{name}");
    }
}
