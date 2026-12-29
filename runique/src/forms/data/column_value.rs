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
    fn without_fraction<T: ValueType + Timelike + Into<Value>>(value: &Value) -> Option<Value> {
        <T as ValueType>::try_from(value.clone())
            .ok()?
            .with_nanosecond(0)
            .map(Into::into)
    }
    without_fraction::<NaiveTime>(value)
        .or_else(|| without_fraction::<NaiveDateTime>(value))
        .or_else(|| without_fraction::<DateTime<Utc>>(value))
}

#[cfg(test)]
#[path = "tests/whole_second_tests.rs"]
mod whole_second_tests;

#[cfg(test)]
#[path = "tests/null_value_tests.rs"]
mod null_value_tests;
