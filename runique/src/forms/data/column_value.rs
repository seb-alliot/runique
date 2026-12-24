//! A field's cleaned text, read into the value its column stores. One reading
//! for every field type, the same `admin_from_form` makes from the model.
use chrono::{DateTime, NaiveDateTime, NaiveTime, Timelike, Utc};
use sea_orm::{
    Value,
    sea_query::{ColumnType, ValueType},
};

use crate::{
    forms::{
        config::field_config::FieldConfig,
        fields::{decode_binary, parse_datetime_local, parse_time, parse_utc_datetime},
    },
    translation::t,
};

/// A field's value read as its column, or as `default` (what the field type
/// stores when no column was given to it). `Ok(None)` when empty.
pub(crate) fn read_field(
    config: &FieldConfig,
    raw: &str,
    default: ColumnType,
) -> Result<Option<Value>, String> {
    if raw.is_empty() {
        return Ok(None);
    }
    column_value(config.column_type.as_ref().unwrap_or(&default), raw).map(Some)
}

/// The six spellings a checkbox or a form sends, in any case. Anything else
/// isn't a boolean: a forged `banana` is refused, never read as `false`.
pub fn parse_bool(raw: &str) -> Option<bool> {
    match raw.to_ascii_lowercase().as_str() {
        "true" | "1" | "on" => Some(true),
        "false" | "0" | "off" => Some(false),
        _ => None,
    }
}

/// `raw` as `column` stores it. `Err` when the text doesn't read as that
/// column's type, or the column is one no form field writes.
pub fn column_value(column: &ColumnType, raw: &str) -> Result<Value, String> {
    let unreadable =
        || t(runique_i18n::keys::framework::forms::error::VALUE_UNCONVERTIBLE).into_owned();
    let number = raw.replace(',', ".");
    let value = match column {
        ColumnType::String(_) | ColumnType::Text | ColumnType::Char(_) => {
            Value::from(raw.to_string())
        }
        // An enum column takes the variant's stored text: the entity's
        // `DeriveActiveEnum` reads it back, refusing an unknown one.
        ColumnType::Enum { .. } => Value::from(raw.to_string()),
        ColumnType::TinyInteger => Value::from(raw.parse::<i8>().map_err(|_| unreadable())?),
        ColumnType::SmallInteger => Value::from(raw.parse::<i16>().map_err(|_| unreadable())?),
        ColumnType::Integer => Value::from(raw.parse::<i32>().map_err(|_| unreadable())?),
        ColumnType::BigInteger => Value::from(raw.parse::<i64>().map_err(|_| unreadable())?),
        ColumnType::TinyUnsigned => Value::from(raw.parse::<u8>().map_err(|_| unreadable())?),
        ColumnType::SmallUnsigned => Value::from(raw.parse::<u16>().map_err(|_| unreadable())?),
        ColumnType::Unsigned => Value::from(raw.parse::<u32>().map_err(|_| unreadable())?),
        ColumnType::BigUnsigned => Value::from(raw.parse::<u64>().map_err(|_| unreadable())?),
        ColumnType::Float => Value::from(
            number
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(unreadable)?,
        ),
        ColumnType::Double => Value::from(
            number
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(unreadable)?,
        ),
        ColumnType::Decimal(_) => {
            Value::from(rust_decimal::Decimal::from_str_exact(&number).map_err(|_| unreadable())?)
        }
        ColumnType::Boolean => Value::from(parse_bool(raw).ok_or_else(unreadable)?),
        ColumnType::Date => Value::from(
            chrono::NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| unreadable())?,
        ),
        ColumnType::Time => Value::from(parse_time(raw).ok_or_else(unreadable)?),
        ColumnType::DateTime | ColumnType::Timestamp => {
            Value::from(parse_datetime_local(raw).ok_or_else(unreadable)?)
        }
        ColumnType::TimestampWithTimeZone => {
            Value::from(parse_utc_datetime(raw).ok_or_else(unreadable)?)
        }
        ColumnType::Uuid => Value::from(uuid::Uuid::parse_str(raw).map_err(|_| unreadable())?),
        ColumnType::Json | ColumnType::JsonBinary => {
            Value::from(serde_json::from_str::<serde_json::Value>(raw).map_err(|_| unreadable())?)
        }
        ColumnType::Binary(_) | ColumnType::VarBinary(_) | ColumnType::Blob => {
            Value::from(decode_binary(raw).ok_or_else(unreadable)?)
        }
        #[cfg(feature = "postgres")]
        ColumnType::Array(item) => match item.as_ref() {
            // An enum's stored values: the entity refuses an unknown one.
            ColumnType::Text | ColumnType::Enum { .. } => {
                Value::from(serde_json::from_str::<Vec<String>>(raw).map_err(|_| unreadable())?)
            }
            ColumnType::Integer => {
                Value::from(serde_json::from_str::<Vec<i32>>(raw).map_err(|_| unreadable())?)
            }
            ColumnType::DateTime => Value::from(
                serde_json::from_str::<Vec<NaiveDateTime>>(raw).map_err(|_| unreadable())?,
            ),
            _ => return Err(unreadable()),
        },
        // Native Postgres types, money, other arrays, vectors…: the migration never
        // creates them from the DSL, and no field knows how to fill one.
        _ => return Err(unreadable()),
    };
    Ok(value)
}

/// `column`'s NULL, typed as its values are: what an emptied nullable field
/// writes. `None` for a column no field fills.
pub(crate) fn null_value(column: &ColumnType) -> Option<Value> {
    Some(match column {
        ColumnType::String(_)
        | ColumnType::Text
        | ColumnType::Char(_)
        | ColumnType::Enum { .. } => Value::from(None::<String>),
        ColumnType::TinyInteger => Value::from(None::<i8>),
        ColumnType::SmallInteger => Value::from(None::<i16>),
        ColumnType::Integer => Value::from(None::<i32>),
        ColumnType::BigInteger => Value::from(None::<i64>),
        ColumnType::TinyUnsigned => Value::from(None::<u8>),
        ColumnType::SmallUnsigned => Value::from(None::<u16>),
        ColumnType::Unsigned => Value::from(None::<u32>),
        ColumnType::BigUnsigned => Value::from(None::<u64>),
        ColumnType::Float => Value::from(None::<f32>),
        ColumnType::Double => Value::from(None::<f64>),
        ColumnType::Decimal(_) => Value::from(None::<rust_decimal::Decimal>),
        ColumnType::Boolean => Value::from(None::<bool>),
        ColumnType::Date => Value::from(None::<chrono::NaiveDate>),
        ColumnType::Time => Value::from(None::<chrono::NaiveTime>),
        ColumnType::DateTime | ColumnType::Timestamp => Value::from(None::<chrono::NaiveDateTime>),
        ColumnType::TimestampWithTimeZone => Value::from(None::<chrono::DateTime<chrono::Utc>>),
        ColumnType::Uuid => Value::from(None::<uuid::Uuid>),
        ColumnType::Json | ColumnType::JsonBinary => Value::from(None::<serde_json::Value>),
        ColumnType::Binary(_) | ColumnType::VarBinary(_) | ColumnType::Blob => {
            Value::from(None::<Vec<u8>>)
        }
        #[cfg(feature = "postgres")]
        ColumnType::Array(item) => match item.as_ref() {
            ColumnType::Text | ColumnType::Enum { .. } => Value::from(None::<Vec<String>>),
            ColumnType::Integer => Value::from(None::<Vec<i32>>),
            ColumnType::DateTime => Value::from(None::<Vec<NaiveDateTime>>),
            _ => return None,
        },
        _ => return None,
    })
}

/// `value` without its fraction of a second, as a time input shows it. `None`
/// for a NULL, or a value that holds no time.
pub(crate) fn whole_second(value: &Value) -> Option<Value> {
    fn cut<T: ValueType + Timelike + Into<Value>>(value: &Value) -> Option<Value> {
        <T as ValueType>::try_from(value.clone())
            .ok()?
            .with_nanosecond(0)
            .map(Into::into)
    }
    cut::<NaiveTime>(value)
        .or_else(|| cut::<NaiveDateTime>(value))
        .or_else(|| cut::<DateTime<Utc>>(value))
}

#[cfg(test)]
mod whole_second_tests {
    use chrono::NaiveDate;

    use super::*;

    #[test]
    fn each_type_of_time_loses_its_fraction_and_nothing_else() {
        let time = |micro| NaiveTime::from_hms_micro_opt(3, 4, 5, micro).unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        let at = |micro| day.and_time(time(micro));
        for (value, cut) in [
            (Value::from(time(123_456)), Value::from(time(0))),
            (Value::from(at(123_456)), Value::from(at(0))),
            (
                Value::from(at(123_456).and_utc()),
                Value::from(at(0).and_utc()),
            ),
            (Value::from(time(0)), Value::from(time(0))),
        ] {
            assert_eq!(whole_second(&value), Some(cut));
        }
    }

    #[test]
    fn a_null_or_a_value_without_a_time_gives_nothing() {
        let day = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        for value in [
            Value::from(None::<NaiveTime>),
            Value::from(day),
            Value::from("03:04:05.5"),
            Value::from(5_i32),
        ] {
            assert_eq!(whole_second(&value), None, "{value:?}");
        }
    }
}

#[cfg(test)]
mod null_value_tests {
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
}
