//! The one value the rows already there take in a required column: typed by
//! the developer, or its default, written as Rust in the migration.
use std::str::FromStr;

use sea_orm::{
    Value,
    prelude::{Date, DateTime, DateTimeUtc, Decimal, Json, Time, Uuid},
};

use crate::migration::{
    data::{column::update::postgres_name, enum_type::type_name, text},
    types::{ColumnType, ParsedColumn},
};

/// Whether one value can be typed for every row: not in a unique column,
/// where two rows can't share it, nor in a column of bytes, nor in one of
/// the types only PostgreSQL has.
pub(crate) fn takes_one_value(column: &ParsedColumn) -> bool {
    !column.unique
        && !matches!(
            column.col_type,
            ColumnType::Binary
                | ColumnType::VarBinary
                | ColumnType::Blob
                | ColumnType::Inet
                | ColumnType::Cidr
                | ColumnType::MacAddr
                | ColumnType::Interval
                | ColumnType::TextArray
                | ColumnType::IntegerArray
                | ColumnType::DateTimeArray
                | ColumnType::EnumArray
        )
}

/// What the column takes, as it is shown to the developer: the values of
/// its enum, or its type with its length or the form of a date.
pub(crate) fn expected(column: &ParsedColumn) -> String {
    if !column.enum_string_values.is_empty() {
        return column.enum_string_values.join(", ");
    }
    let name = column.col_type.as_str();
    match (column.col_type, column.max_length, column.decimal_len) {
        (ColumnType::String, Some(max), _) => format!("{name} (max {max})"),
        (ColumnType::Decimal, _, Some((digits, places))) => format!("{name} ({digits}, {places})"),
        (ColumnType::Boolean, ..) => format!("{name} (true, false)"),
        (ColumnType::Date, ..) => format!("{name} (2026-01-31)"),
        (ColumnType::Time, ..) => format!("{name} (14:30:00)"),
        (ColumnType::DateTime | ColumnType::Timestamp, ..) => {
            format!("{name} (2026-01-31 14:30:00)")
        }
        (ColumnType::TimestampWithTimeZone, ..) => format!("{name} (2026-01-31T14:30:00+00:00)"),
        _ => name.to_string(),
    }
}

/// `typed` as the Rust expression the migration gives the rows, of the type
/// the entities write in such a column; `None` when the column doesn't take
/// it. A text is kept as it was typed, its spaces included.
pub(crate) fn one_value(column: &ParsedColumn, typed: &str) -> Option<String> {
    if !takes_one_value(column) {
        return None;
    }
    written(column, typed)
}

/// What the rows without a value take from the default of `column`, when it
/// becomes required; `None` when it has no default, or one its type doesn't
/// take.
pub(crate) fn default_value(column: &ParsedColumn) -> Option<String> {
    if column.has_default_now {
        return Some("Expr::current_timestamp()".into());
    }
    let default = match syn::parse_str::<syn::Lit>(column.default_value.as_deref()?).ok()? {
        syn::Lit::Str(value) => value.value(),
        syn::Lit::Int(value) => value.base10_digits().to_string(),
        syn::Lit::Float(value) => value.base10_digits().to_string(),
        syn::Lit::Bool(value) => value.value.to_string(),
        _ => return None,
    };
    written(column, &default)
}

/// `typed` as the Rust expression of the type of `column`. PostgreSQL reads
/// an array from its text, once told which type it is.
fn written(column: &ParsedColumn, typed: &str) -> Option<String> {
    if let ColumnType::TextArray | ColumnType::IntegerArray | ColumnType::DateTimeArray =
        column.col_type
    {
        return Some(format!(
            "Expr::val({}).cast_as(Alias::new(\"{}\"))",
            text(typed),
            postgres_name(column.col_type)
        ));
    }
    let enum_name = type_name(column.enum_name.as_deref().unwrap_or(&column.name));
    if column.col_type == ColumnType::EnumArray {
        return Some(format!(
            "Expr::val({}).as_enum(Alias::new({}))",
            text(typed),
            text(&format!("{enum_name}[]"))
        ));
    }
    let value = rust(&typed_value(column, typed)?)?;
    if column.enum_string_values.is_empty() {
        return Some(format!("Expr::val({value})"));
    }
    Some(format!(
        "Expr::val({value}).as_enum(Alias::new({}))",
        text(&enum_name)
    ))
}

/// `typed` in the type the entities write in such a column; `None` when the
/// column doesn't take it. A text is kept as it was typed.
pub(crate) fn typed_value(column: &ParsedColumn, typed: &str) -> Option<Value> {
    if !column.enum_string_values.is_empty() {
        return column
            .enum_string_values
            .iter()
            .any(|value| value == typed)
            .then(|| typed.into());
    }
    let trimmed = typed.trim();
    Some(match column.col_type {
        ColumnType::String | ColumnType::Text | ColumnType::Char => {
            let fits = column
                .max_length
                .is_none_or(|max| typed.chars().count() <= max as usize);
            fits.then(|| typed.into())?
        }
        ColumnType::TinyInteger => integer::<i8>(trimmed)?,
        ColumnType::SmallInteger => integer::<i16>(trimmed)?,
        ColumnType::Integer => integer::<i32>(trimmed)?,
        ColumnType::BigInteger => integer::<i64>(trimmed)?,
        ColumnType::Unsigned => integer::<u32>(trimmed)?,
        // sea gives PostgreSQL and SQLite an `i64`, and panics above it.
        ColumnType::BigUnsigned => integer::<u64>(trimmed)?,
        ColumnType::Float => {
            let value = trimmed.parse::<f32>().ok()?;
            value.is_finite().then(|| value.into())?
        }
        ColumnType::Double => {
            let value = trimmed.parse::<f64>().ok()?;
            value.is_finite().then(|| value.into())?
        }
        ColumnType::Boolean => trimmed.parse::<bool>().ok()?.into(),
        ColumnType::Decimal => {
            let value = trimmed.parse::<Decimal>().ok()?.normalize();
            decimal_fits(&value, column.decimal_len).then(|| value.into())?
        }
        ColumnType::Date => trimmed.parse::<Date>().ok()?.into(),
        ColumnType::Time => trimmed.parse::<Time>().ok()?.into(),
        ColumnType::DateTime | ColumnType::Timestamp => trimmed
            .replacen(' ', "T", 1)
            .parse::<DateTime>()
            .ok()?
            .into(),
        ColumnType::TimestampWithTimeZone => trimmed
            .replacen(' ', "T", 1)
            .parse::<DateTimeUtc>()
            .ok()?
            .into(),
        ColumnType::Uuid => trimmed.parse::<Uuid>().ok()?.into(),
        ColumnType::Json | ColumnType::JsonBinary => trimmed.parse::<Json>().ok()?.into(),
        ColumnType::Binary
        | ColumnType::VarBinary
        | ColumnType::Blob
        | ColumnType::Inet
        | ColumnType::Cidr
        | ColumnType::MacAddr
        | ColumnType::Interval
        | ColumnType::TextArray
        | ColumnType::IntegerArray
        | ColumnType::DateTimeArray
        | ColumnType::EnumArray
        | ColumnType::Enum => return None,
    })
}

/// A value of `typed_value` as the migration writes it.
fn rust(value: &Value) -> Option<String> {
    Some(match value {
        Value::String(Some(value)) => text(value),
        Value::BigInt(Some(value)) => format!("{value}i64"),
        Value::Float(Some(value)) => format!("{value:?}f32"),
        Value::Double(Some(value)) => format!("{value:?}f64"),
        Value::Bool(Some(value)) => value.to_string(),
        Value::Decimal(Some(value)) => parsed("Decimal", value),
        Value::ChronoDate(Some(value)) => parsed("Date", value),
        Value::ChronoTime(Some(value)) => parsed("Time", value),
        Value::ChronoDateTime(Some(value)) => parsed("DateTime", &format!("{value:?}")),
        Value::ChronoDateTimeUtc(Some(value)) => parsed("DateTimeUtc", &value.to_rfc3339()),
        Value::Uuid(Some(value)) => parsed("Uuid", value),
        Value::Json(Some(value)) => parsed("Json", value),
        _ => return None,
    })
}

/// A whole number the type `T` holds.
fn integer<T: FromStr + TryInto<i64>>(typed: &str) -> Option<Value> {
    let value: i64 = typed.parse::<T>().ok()?.try_into().ok()?;
    Some(value.into())
}

/// Whether `value`, without its trailing zeros, has the digits and the
/// places of `DECIMAL(digits, places)` at most.
fn decimal_fits(value: &Decimal, len: Option<(u32, u32)>) -> bool {
    let Some((digits, places)) = len else {
        return true;
    };
    let whole = value.trunc().abs();
    let before = if whole.is_zero() {
        0
    } else {
        whole.to_string().len()
    };
    value.scale() <= places && before <= digits.saturating_sub(places) as usize
}

/// `value` read again when the migration runs, as `name` of sea's prelude.
fn parsed(name: &str, value: &impl ToString) -> String {
    format!(
        "{}.parse::<sea_orm::prelude::{name}>().map_err(|error| DbErr::Custom(error.to_string()))?",
        text(&value.to_string())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(col_type: ColumnType) -> ParsedColumn {
        ParsedColumn {
            name: "c".into(),
            col_type,
            ..ParsedColumn::default()
        }
    }

    fn read_again(name: &str, value: &str) -> String {
        format!(
            "Expr::val({value:?}.parse::<sea_orm::prelude::{name}>().map_err(|error| DbErr::Custom(error.to_string()))?)"
        )
    }

    #[test]
    fn a_value_is_written_in_the_type_of_its_column() {
        let uuid = "67e55044-10b1-426f-9247-bb680e5fe0c8";
        for (col_type, typed, written) in [
            (
                ColumnType::String,
                " a \"b\" ",
                r#"Expr::val(" a \"b\" ")"#.to_string(),
            ),
            (ColumnType::Text, "", r#"Expr::val("")"#.to_string()),
            (
                ColumnType::TinyInteger,
                "-128",
                "Expr::val(-128i64)".to_string(),
            ),
            (
                ColumnType::SmallInteger,
                "32767",
                "Expr::val(32767i64)".to_string(),
            ),
            (ColumnType::Integer, " 7 ", "Expr::val(7i64)".to_string()),
            (
                ColumnType::BigInteger,
                "3000000000",
                "Expr::val(3000000000i64)".to_string(),
            ),
            (
                ColumnType::Unsigned,
                "4294967295",
                "Expr::val(4294967295i64)".to_string(),
            ),
            (
                ColumnType::BigUnsigned,
                "9223372036854775807",
                "Expr::val(9223372036854775807i64)".to_string(),
            ),
            (ColumnType::Float, "1", "Expr::val(1.0f32)".to_string()),
            (ColumnType::Double, "1.5", "Expr::val(1.5f64)".to_string()),
            (ColumnType::Boolean, "true", "Expr::val(true)".to_string()),
            (ColumnType::Decimal, "12.50", read_again("Decimal", "12.5")),
            (
                ColumnType::Date,
                "2026-01-31",
                read_again("Date", "2026-01-31"),
            ),
            (ColumnType::Time, "14:30:00", read_again("Time", "14:30:00")),
            (
                ColumnType::DateTime,
                "2026-01-31 14:30:00",
                read_again("DateTime", "2026-01-31T14:30:00"),
            ),
            (
                ColumnType::Timestamp,
                "2026-01-31T14:30:00",
                read_again("DateTime", "2026-01-31T14:30:00"),
            ),
            (
                ColumnType::TimestampWithTimeZone,
                "2026-01-31T14:30:00+02:00",
                read_again("DateTimeUtc", "2026-01-31T12:30:00+00:00"),
            ),
            (ColumnType::Uuid, uuid, read_again("Uuid", uuid)),
            (ColumnType::Json, "[1, 2]", read_again("Json", "[1,2]")),
        ] {
            assert_eq!(
                one_value(&of(col_type), typed),
                Some(written),
                "{col_type:?}"
            );
        }
    }

    #[test]
    fn what_is_written_is_read_again() {
        assert!("2026-01-31T14:30:00".parse::<DateTime>().is_ok());
        assert!("2026-01-31T12:30:00+00:00".parse::<DateTimeUtc>().is_ok());
    }

    #[test]
    fn a_value_of_another_type_or_out_of_its_bounds_is_refused() {
        for (col_type, typed) in [
            (ColumnType::TinyInteger, "128"),
            (ColumnType::SmallInteger, "32768"),
            (ColumnType::Integer, "2147483648"),
            (ColumnType::Integer, "1.5"),
            (ColumnType::Integer, ""),
            (ColumnType::BigInteger, "9223372036854775808"),
            (ColumnType::Unsigned, "-1"),
            (ColumnType::BigUnsigned, "-1"),
            (ColumnType::BigUnsigned, "9223372036854775808"),
            (ColumnType::Float, "1e39"),
            (ColumnType::Double, "NaN"),
            (ColumnType::Boolean, "oui"),
            (ColumnType::Decimal, "a"),
            (ColumnType::Date, "2026-02-30"),
            (ColumnType::Time, "25:00:00"),
            (ColumnType::DateTime, "2026-01-31"),
            (ColumnType::TimestampWithTimeZone, "2026-01-31T14:30:00"),
            (ColumnType::Uuid, "a"),
            (ColumnType::Json, "{"),
        ] {
            assert_eq!(one_value(&of(col_type), typed), None, "{col_type:?}");
        }
    }

    #[test]
    fn a_length_and_a_precision_bound_the_value() {
        let text = ParsedColumn {
            max_length: Some(2),
            ..of(ColumnType::String)
        };
        assert!(one_value(&text, "éé").is_some());
        assert!(one_value(&text, "ééé").is_none());

        let price = ParsedColumn {
            decimal_len: Some((4, 2)),
            ..of(ColumnType::Decimal)
        };
        for (typed, taken) in [
            ("99.99", true),
            ("-99.99", true),
            ("0.5", true),
            ("1.500", true),
            ("100", false),
            ("1.234", false),
        ] {
            assert_eq!(one_value(&price, typed).is_some(), taken, "{typed}");
        }
    }

    // Bound as a text, an array needs its type named: PostgreSQL turns no
    // text into an array on its own.
    #[test]
    fn the_default_of_an_array_is_given_to_the_rows_as_an_array() {
        for (col_type, name) in [
            (ColumnType::TextArray, "text[]"),
            (ColumnType::IntegerArray, "integer[]"),
            (ColumnType::DateTimeArray, "timestamp without time zone[]"),
        ] {
            let column = ParsedColumn {
                default_value: Some(r#""{}""#.into()),
                ..of(col_type)
            };
            assert_eq!(
                default_value(&column),
                Some(format!(
                    r#"Expr::val("{{}}").cast_as(Alias::new("{name}"))"#
                ))
            );
            assert!(!takes_one_value(&column), "{col_type}");
        }
    }

    #[test]
    fn an_enum_takes_one_of_its_values_only() {
        let mood = ParsedColumn {
            enum_name: Some("Mood".into()),
            enum_string_values: vec!["Happy".into(), "Sad".into()],
            ..of(ColumnType::String)
        };
        assert_eq!(
            one_value(&mood, "Sad").as_deref(),
            Some(r#"Expr::val("Sad").as_enum(Alias::new("mood"))"#)
        );
        assert_eq!(one_value(&mood, "sad"), None);
        assert_eq!(expected(&mood), "Happy, Sad");
    }

    #[test]
    fn a_unique_column_and_a_column_of_bytes_take_no_common_value() {
        let unique = ParsedColumn {
            unique: true,
            ..of(ColumnType::String)
        };
        assert!(!takes_one_value(&unique));
        assert_eq!(one_value(&unique, "a"), None);
        for col_type in [ColumnType::Binary, ColumnType::VarBinary, ColumnType::Blob] {
            assert!(!takes_one_value(&of(col_type)), "{col_type:?}");
            assert_eq!(one_value(&of(col_type), "a"), None, "{col_type:?}");
        }
        assert!(takes_one_value(&of(ColumnType::String)));
    }

    // Written in the type of the column, as a typed value is: bound as a
    // text, a date or an enum value would be refused by PostgreSQL.
    #[test]
    fn a_default_is_given_to_the_rows_in_the_type_of_its_column() {
        let with = |col_type, default: &str| ParsedColumn {
            default_value: Some(default.into()),
            ..of(col_type)
        };
        for (column, taken) in [
            (
                with(ColumnType::String, r#""a \"b\"""#),
                r#"Expr::val("a \"b\"")"#.to_string(),
            ),
            (with(ColumnType::Integer, "3"), "Expr::val(3i64)".into()),
            (with(ColumnType::Integer, "- 3"), "Expr::val(-3i64)".into()),
            (with(ColumnType::Double, "1.5"), "Expr::val(1.5f64)".into()),
            (with(ColumnType::Boolean, "true"), "Expr::val(true)".into()),
            (
                with(ColumnType::Decimal, "12.50"),
                read_again("Decimal", "12.5"),
            ),
            (
                with(ColumnType::Date, r#""2026-01-31""#),
                read_again("Date", "2026-01-31"),
            ),
            (
                ParsedColumn {
                    enum_name: Some("Mood".into()),
                    enum_string_values: vec!["Happy".into(), "Sad".into()],
                    ..with(ColumnType::String, r#""Sad""#)
                },
                r#"Expr::val("Sad").as_enum(Alias::new("mood"))"#.into(),
            ),
            (
                ParsedColumn {
                    unique: true,
                    ..with(ColumnType::String, r#""a""#)
                },
                r#"Expr::val("a")"#.into(),
            ),
            (
                ParsedColumn {
                    has_default_now: true,
                    ..of(ColumnType::DateTime)
                },
                "Expr::current_timestamp()".into(),
            ),
        ] {
            assert_eq!(default_value(&column), Some(taken), "{column:?}");
        }
        assert_eq!(default_value(&of(ColumnType::String)), None);
        assert_eq!(default_value(&with(ColumnType::Date, r#""soon""#)), None);
    }

    #[test]
    fn the_developer_is_told_what_the_column_takes() {
        assert_eq!(expected(&of(ColumnType::Integer)), "Integer");
        assert_eq!(expected(&of(ColumnType::Date)), "Date (2026-01-31)");
        assert_eq!(
            expected(&ParsedColumn {
                max_length: Some(40),
                ..of(ColumnType::String)
            }),
            "String (max 40)"
        );
        assert_eq!(
            expected(&ParsedColumn {
                decimal_len: Some((10, 2)),
                ..of(ColumnType::Decimal)
            }),
            "Decimal (10, 2)"
        );
        // The example shown is a value the column takes.
        for col_type in [
            ColumnType::Date,
            ColumnType::Time,
            ColumnType::DateTime,
            ColumnType::TimestampWithTimeZone,
        ] {
            let shown = expected(&of(col_type));
            let example = shown.split_once('(').unwrap().1.trim_end_matches(')');
            assert!(one_value(&of(col_type), example).is_some(), "{shown}");
        }
    }
}
