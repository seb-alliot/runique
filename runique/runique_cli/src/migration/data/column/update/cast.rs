use std::borrow::Cow;

use crate::migration::types::{ColumnType, ParsedColumn};

/// The value of the column `from`, turned into the type `to` takes, for the
/// `USING` of PostgreSQL: it changes no type without being told how, unless
/// the one fits in the other.
///
/// The type is named without its length or its precision. A cast to
/// `varchar(3)` cuts a longer value without a word; with the bare type, the
/// column itself refuses it, and nothing is lost.
pub(super) fn cast(from: &ParsedColumn, to: &ParsedColumn) -> String {
    let (was, is) = (type_name(from), type_name(to));
    let arrays = [from, to].iter().all(|column| {
        matches!(
            column.col_type,
            ColumnType::TextArray
                | ColumnType::IntegerArray
                | ColumnType::DateTimeArray
                | ColumnType::EnumArray
        )
    });
    let mut value = format!("Expr::col(Alias::new(\"{}\"))", to.name);
    if by_text(from, to) {
        value.push_str(&cast_as(if arrays { "text[]" } else { "text" }));
    } else if by_integer(&was, &is) {
        value.push_str(&cast_as("integer"));
    }
    value.push_str(&cast_as(&is));
    value
}

fn cast_as(name: &str) -> String {
    format!(".cast_as(Alias::new({name:?}))")
}

/// The type of the column as PostgreSQL names it: that of its enum for an
/// enum column.
fn type_name(column: &ParsedColumn) -> Cow<'_, str> {
    if column.enum_string_values.is_empty() {
        return postgres_name(column.col_type).into();
    }
    let name = column.enum_name.as_deref().unwrap_or(&column.name);
    match column.col_type {
        ColumnType::EnumArray => format!("{name}[]").into(),
        _ => name.into(),
    }
}

/// Whether the cast goes through `text`: between an enum and what is not a
/// string, PostgreSQL having no other; through `text[]` between two arrays.
fn by_text(from: &ParsedColumn, to: &ParsedColumn) -> bool {
    let (was_enum, is_enum) = (
        !from.enum_string_values.is_empty(),
        !to.enum_string_values.is_empty(),
    );
    let is_text = |column: &ParsedColumn| matches!(&*type_name(column), "text" | "text[]");
    (was_enum && !is_text(to)) || (is_enum && !is_text(from))
}

/// Whether the cast goes through `integer`: between a boolean and a whole
/// number, the only one PostgreSQL has.
fn by_integer(from: &str, to: &str) -> bool {
    let whole = |name: &str| matches!(name, "smallint" | "bigint");
    (from == "bool" && whole(to)) || (whole(from) && to == "bool")
}

/// The type as PostgreSQL names it, as sea-query writes it there. The
/// strings are all `text`: a `varchar` or a `char` takes it back, its length
/// checked.
pub(in crate::migration::data::column) fn postgres_name(col_type: ColumnType) -> &'static str {
    match col_type {
        ColumnType::String | ColumnType::Text | ColumnType::Char | ColumnType::Enum => "text",
        ColumnType::TinyInteger | ColumnType::SmallInteger => "smallint",
        ColumnType::Integer => "integer",
        ColumnType::BigInteger | ColumnType::Unsigned | ColumnType::BigUnsigned => "bigint",
        ColumnType::Float => "real",
        ColumnType::Double => "double precision",
        ColumnType::Decimal => "decimal",
        ColumnType::Boolean => "bool",
        ColumnType::DateTime | ColumnType::Timestamp => "timestamp without time zone",
        ColumnType::TimestampWithTimeZone => "timestamp with time zone",
        ColumnType::Date => "date",
        ColumnType::Time => "time",
        ColumnType::Uuid => "uuid",
        ColumnType::Json => "json",
        ColumnType::JsonBinary => "jsonb",
        ColumnType::Binary | ColumnType::VarBinary | ColumnType::Blob => "bytea",
        ColumnType::Inet => "inet",
        ColumnType::Cidr => "cidr",
        ColumnType::MacAddr => "macaddr",
        ColumnType::Interval => "interval",
        // An array of an enum is named after its enum: `type_name`.
        ColumnType::TextArray | ColumnType::EnumArray => "text[]",
        ColumnType::IntegerArray => "integer[]",
        ColumnType::DateTimeArray => "timestamp without time zone[]",
    }
}

#[cfg(test)]
mod tests {
    use sea_orm_migration::prelude::{
        Alias, ColumnDef, Expr, ExprTrait, PostgresQueryBuilder, Table,
    };

    use super::*;
    use crate::migration::data::column::sample_column;

    fn of(from: ColumnType, to: ColumnType) -> String {
        let column = |col_type| ParsedColumn {
            col_type,
            max_length: Some(3),
            ..sample_column("n")
        };
        cast(&column(from), &column(to))
    }

    #[test]
    fn a_value_is_cast_to_the_bare_type() {
        for (from, to, name) in [
            (ColumnType::Integer, ColumnType::BigInteger, "bigint"),
            (ColumnType::Text, ColumnType::String, "text"),
            (ColumnType::String, ColumnType::Uuid, "uuid"),
            (ColumnType::Integer, ColumnType::Boolean, "bool"),
            (ColumnType::Boolean, ColumnType::Integer, "integer"),
            (ColumnType::Boolean, ColumnType::String, "text"),
        ] {
            assert_eq!(
                of(from, to),
                format!("Expr::col(Alias::new(\"n\")).cast_as(Alias::new(\"{name}\"))"),
                "{from} -> {to}"
            );
        }
    }

    #[test]
    fn a_boolean_and_a_whole_number_meet_through_integer() {
        for (from, to, name) in [
            (ColumnType::Boolean, ColumnType::BigInteger, "bigint"),
            (ColumnType::Boolean, ColumnType::SmallInteger, "smallint"),
            (ColumnType::TinyInteger, ColumnType::Boolean, "bool"),
            (ColumnType::Unsigned, ColumnType::Boolean, "bool"),
        ] {
            assert_eq!(
                of(from, to),
                format!(
                    "Expr::col(Alias::new(\"n\")).cast_as(Alias::new(\"integer\")).cast_as(Alias::new(\"{name}\"))"
                ),
                "{from} -> {to}"
            );
        }
    }

    #[test]
    fn an_enum_and_what_is_not_a_string_meet_through_text() {
        let plain = |col_type| ParsedColumn {
            col_type,
            ..sample_column("n")
        };
        let mood = ParsedColumn {
            enum_name: Some("Mood".into()),
            enum_string_values: vec!["1".into()],
            ..sample_column("n")
        };
        let column = r#"Expr::col(Alias::new("n"))"#;
        let (text, integer) = (plain(ColumnType::Text), plain(ColumnType::Integer));
        for (from, to, casts) in [
            (&text, &mood, &["Mood"][..]),
            (&mood, &text, &["text"][..]),
            (&integer, &mood, &["text", "Mood"][..]),
            (&mood, &integer, &["text", "integer"][..]),
        ] {
            let casts: String = casts.iter().map(|name| cast_as(name)).collect();
            assert_eq!(cast(from, to), format!("{column}{casts}"));
        }
    }

    #[test]
    fn the_array_of_an_enum_is_cast_through_an_array_of_text() {
        let array = |name: &str| ParsedColumn {
            col_type: ColumnType::EnumArray,
            enum_name: Some(name.into()),
            enum_string_values: vec!["1".into()],
            ..sample_column("n")
        };
        let texts = ParsedColumn {
            col_type: ColumnType::TextArray,
            ..sample_column("n")
        };
        let (mood, kind) = (array("\"Mood\""), array("Kind"));
        let column = r#"Expr::col(Alias::new("n"))"#;
        for (from, to, casts) in [
            (&texts, &mood, &["\"Mood\"[]"][..]),
            (&mood, &texts, &["text[]"][..]),
            (&mood, &kind, &["text[]", "Kind[]"][..]),
        ] {
            let casts: String = casts.iter().map(|name| cast_as(name)).collect();
            assert_eq!(cast(from, to), format!("{column}{casts}"));
        }
    }

    // The statement the migration builds, as sea-query gives it to
    // PostgreSQL: `USING` belongs to the type only when nothing follows it.
    #[test]
    fn postgres_receives_the_type_then_how_to_reach_it() {
        let statement = Table::alter()
            .table(Alias::new("items"))
            .modify_column(
                ColumnDef::new(Alias::new("n")).big_integer().using(
                    Expr::col(Alias::new("n"))
                        .cast_as(Alias::new("integer"))
                        .cast_as(Alias::new("bigint")),
                ),
            )
            .to_string(PostgresQueryBuilder);
        assert_eq!(
            statement,
            r#"ALTER TABLE "items" ALTER COLUMN "n" TYPE bigint USING CAST(CAST("n" AS integer) AS bigint)"#
        );
    }
}
