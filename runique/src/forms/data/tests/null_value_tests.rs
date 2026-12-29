use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use sea_orm::sea_query::{Alias, IntoIden, StringLen};

use super::*;

#[test]
fn text_like_columns_give_a_string_null() {
    let enum_column = ColumnType::Enum {
        name: Alias::new("e").into_iden(),
        variants: Vec::new(),
    };
    for column in [
        ColumnType::String(StringLen::None),
        ColumnType::Text,
        ColumnType::Char(None),
        enum_column,
    ] {
        assert_eq!(null_value(&column), Some(Value::String(None)));
    }
}

#[test]
fn each_integer_width_gives_its_own_null() {
    assert_eq!(
        null_value(&ColumnType::TinyInteger),
        Some(Value::TinyInt(None))
    );
    assert_eq!(
        null_value(&ColumnType::SmallInteger),
        Some(Value::SmallInt(None))
    );
    assert_eq!(null_value(&ColumnType::Integer), Some(Value::Int(None)));
    assert_eq!(
        null_value(&ColumnType::BigInteger),
        Some(Value::BigInt(None))
    );
    assert_eq!(
        null_value(&ColumnType::TinyUnsigned),
        Some(Value::TinyUnsigned(None))
    );
    assert_eq!(
        null_value(&ColumnType::SmallUnsigned),
        Some(Value::SmallUnsigned(None))
    );
    assert_eq!(
        null_value(&ColumnType::Unsigned),
        Some(Value::Unsigned(None))
    );
    assert_eq!(
        null_value(&ColumnType::BigUnsigned),
        Some(Value::BigUnsigned(None))
    );
}

#[test]
fn floats_booleans_and_decimals_give_their_own_null() {
    assert_eq!(null_value(&ColumnType::Float), Some(Value::Float(None)));
    assert_eq!(null_value(&ColumnType::Double), Some(Value::Double(None)));
    assert_eq!(null_value(&ColumnType::Boolean), Some(Value::Bool(None)));
    assert_eq!(
        null_value(&ColumnType::Decimal(None)),
        Some(Value::from(None::<rust_decimal::Decimal>))
    );
}

#[test]
fn date_and_time_columns_give_their_own_null() {
    assert_eq!(
        null_value(&ColumnType::Date),
        Some(Value::from(None::<NaiveDate>))
    );
    assert_eq!(
        null_value(&ColumnType::Time),
        Some(Value::from(None::<NaiveTime>))
    );
    for column in [ColumnType::DateTime, ColumnType::Timestamp] {
        assert_eq!(
            null_value(&column),
            Some(Value::from(None::<NaiveDateTime>))
        );
    }
    assert_eq!(
        null_value(&ColumnType::TimestampWithTimeZone),
        Some(Value::from(None::<DateTime<Utc>>))
    );
}

#[test]
fn uuid_json_and_binary_columns_give_their_own_null() {
    assert_eq!(
        null_value(&ColumnType::Uuid),
        Some(Value::from(None::<uuid::Uuid>))
    );
    for column in [ColumnType::Json, ColumnType::JsonBinary] {
        assert_eq!(
            null_value(&column),
            Some(Value::from(None::<serde_json::Value>))
        );
    }
    for column in [
        ColumnType::Binary(4),
        ColumnType::VarBinary(StringLen::None),
        ColumnType::Blob,
    ] {
        assert_eq!(null_value(&column), Some(Value::from(None::<Vec<u8>>)));
    }
}

#[cfg(feature = "postgres")]
#[test]
fn an_array_is_read_from_a_json_list_of_what_it_holds() {
    use sea_orm::sea_query::RcOrArc;

    let array = |item| ColumnType::Array(RcOrArc::new(item));
    let (texts, numbers) = (array(ColumnType::Text), array(ColumnType::Integer));
    let dates = array(ColumnType::DateTime);
    let at = |micro| {
        NaiveDate::from_ymd_opt(2026, 1, 31)
            .and_then(|day| day.and_hms_micro_opt(14, 30, 0, micro))
            .unwrap()
    };
    let moods = array(ColumnType::Enum {
        name: Alias::new("mood").into_iden(),
        variants: Vec::new(),
    });
    assert_eq!(
        column_value(&moods, r#"["Sad"]"#),
        Ok(Value::from(vec!["Sad".to_string()]))
    );
    assert_eq!(null_value(&moods), Some(Value::from(None::<Vec<String>>)));
    assert_eq!(
        column_value(&texts, r#"["a", "b"]"#),
        Ok(Value::from(vec!["a".to_string(), "b".to_string()]))
    );
    assert_eq!(
        column_value(&texts, "[]"),
        Ok(Value::from(Vec::<String>::new()))
    );
    assert_eq!(
        column_value(&numbers, "[3, -1]"),
        Ok(Value::from(vec![3, -1]))
    );
    assert_eq!(
        column_value(
            &dates,
            r#"["2026-01-31T14:30:00", "2026-01-31T14:30:00.123456"]"#
        ),
        Ok(Value::from(vec![at(0), at(123_456)]))
    );
    assert_eq!(
        column_value(&dates, "[]"),
        Ok(Value::from(Vec::<NaiveDateTime>::new()))
    );
    for (column, raw) in [
        (&texts, "a, b"),
        (&texts, "[1]"),
        (&numbers, r#"["1"]"#),
        (&numbers, "{}"),
        (&dates, "[1]"),
        (&dates, r#"["2026-01-31"]"#),
    ] {
        assert!(column_value(column, raw).is_err(), "{raw}");
    }
    assert_eq!(null_value(&texts), Some(Value::from(None::<Vec<String>>)));
    assert_eq!(null_value(&numbers), Some(Value::from(None::<Vec<i32>>)));
    assert_eq!(
        null_value(&dates),
        Some(Value::from(None::<Vec<NaiveDateTime>>))
    );
    assert_eq!(null_value(&array(ColumnType::Boolean)), None);
}

#[test]
fn a_column_no_field_fills_has_no_null() {
    assert_eq!(null_value(&ColumnType::Money(None)), None);
    assert_eq!(null_value(&ColumnType::Inet), None);
}

#[test]
fn a_null_is_a_different_variant_from_a_present_value() {
    assert_ne!(null_value(&ColumnType::Integer), Some(Value::BigInt(None)));
    assert_ne!(null_value(&ColumnType::Integer), Some(Value::Int(Some(0))));
}
