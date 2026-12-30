//! A field's cleaned text, read into the value its column stores. One reading
//! for every field type, the same `admin_from_form` makes from the model.
use std::{borrow::Cow, str::FromStr};

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Utc};
use sea_orm::{
    Value,
    sea_query::{ColumnType, ValueType},
};
use serde::de::DeserializeOwned;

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
    typed_value(column, Some(raw)).ok_or_else(|| {
        t(runique_i18n::keys::framework::forms::error::VALUE_UNCONVERTIBLE).into_owned()
    })
}

/// `column`'s NULL, typed as its values are: what an emptied nullable field
/// writes. `None` for a column no field fills.
pub(crate) fn null_value(column: &ColumnType) -> Option<Value> {
    typed_value(column, None)
}

/// The `T` that `read` makes of the text, or its NULL without a text. `None`
/// when the text doesn't read as a `T`.
fn typed<T>(raw: Option<&str>, read: impl FnOnce(&str) -> Option<T>) -> Option<Value>
where
    Option<T>: Into<Value>,
{
    match raw {
        Some(raw) => Some(Some(read(raw)?).into()),
        None => Some(None::<T>.into()),
    }
}

fn parsed<T: FromStr>(raw: &str) -> Option<T> {
    raw.parse().ok()
}

fn from_json<T: DeserializeOwned>(raw: &str) -> Option<T> {
    serde_json::from_str(raw).ok()
}

/// What `column` stores: the value of the text `raw`, or its NULL without one.
/// `None` when the text doesn't read as that type, or no field writes it.
fn typed_value(column: &ColumnType, raw: Option<&str>) -> Option<Value> {
    match column {
        // An enum column takes the variant's stored text: the entity's
        // `DeriveActiveEnum` reads it back, refusing an unknown one.
        ColumnType::String(_)
        | ColumnType::Text
        | ColumnType::Char(_)
        | ColumnType::Enum { .. } => typed(raw, |raw| Some(raw.to_string())),
        ColumnType::TinyInteger => typed(raw, parsed::<i8>),
        ColumnType::SmallInteger => typed(raw, parsed::<i16>),
        ColumnType::Integer => typed(raw, parsed::<i32>),
        ColumnType::BigInteger => typed(raw, parsed::<i64>),
        ColumnType::TinyUnsigned => typed(raw, parsed::<u8>),
        ColumnType::SmallUnsigned => typed(raw, parsed::<u16>),
        ColumnType::Unsigned => typed(raw, parsed::<u32>),
        ColumnType::BigUnsigned => typed(raw, parsed::<u64>),
        ColumnType::Float => typed(raw, |raw| {
            parsed::<f32>(&with_point(raw)).filter(|v| v.is_finite())
        }),
        ColumnType::Double => typed(raw, |raw| {
            parsed::<f64>(&with_point(raw)).filter(|v| v.is_finite())
        }),
        ColumnType::Decimal(_) => typed(raw, |raw| {
            rust_decimal::Decimal::from_str_exact(&with_point(raw)).ok()
        }),
        ColumnType::Boolean => typed(raw, parse_bool),
        ColumnType::Date => typed(raw, |raw| NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok()),
        ColumnType::Time => typed(raw, parse_time),
        ColumnType::DateTime | ColumnType::Timestamp => typed(raw, parse_datetime_local),
        ColumnType::TimestampWithTimeZone => typed(raw, parse_utc_datetime),
        ColumnType::Uuid => typed(raw, |raw| uuid::Uuid::parse_str(raw).ok()),
        ColumnType::Json | ColumnType::JsonBinary => typed(raw, from_json::<serde_json::Value>),
        ColumnType::Binary(_) | ColumnType::VarBinary(_) | ColumnType::Blob => {
            typed(raw, decode_binary)
        }
        #[cfg(feature = "postgres")]
        ColumnType::Array(item) => match item.as_ref() {
            // An enum's stored values: the entity refuses an unknown one.
            ColumnType::Text | ColumnType::Enum { .. } => typed(raw, from_json::<Vec<String>>),
            ColumnType::Integer => typed(raw, from_json::<Vec<i32>>),
            ColumnType::DateTime => typed(raw, from_json::<Vec<NaiveDateTime>>),
            _ => None,
        },
        // Native Postgres types, money, other arrays, vectors…: the migration never
        // creates them from the DSL, and no field knows how to fill one.
        _ => None,
    }
}

/// A number typed with a decimal comma, with the point a parser reads.
fn with_point(number: &str) -> Cow<'_, str> {
    match number.contains(',') {
        true => number.replace(',', ".").into(),
        false => number.into(),
    }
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
