//! What an index of `meta:` asks of the fields it names.
use runique_i18n::keys::crates::dsl::error;
use syn::{Ident, Result};

use crate::{
    ColumnType,
    ast::{
        EnumBackingType, EnumDef, EnumVariant, FieldDef, FieldType, IndexTest, IndexValue, MetaDef,
    },
    message::say,
};

/// What the values of a field are, for an index.
enum Kind<'a> {
    Text,
    Integer,
    Number,
    Bool,
    Enum(&'a EnumDef),
    /// A date, a uuid, a json, bytes, an array.
    Other,
}

/// The value of a test is one the field can hold, and an index made to
/// search a text is on texts. The names are checked before, by
/// `validate_meta_field_refs`.
pub(in crate::parser) fn validate_indexes(
    meta: &Option<MetaDef>,
    fields: &[FieldDef],
    enums: &[EnumDef],
) -> Result<()> {
    let Some(meta) = meta else {
        return Ok(());
    };
    for group in meta.unique_together.iter().chain(&meta.indexes) {
        if let Some(method) = &group.method {
            for column in &group.columns {
                if !matches!(kind_of(column, fields, enums), Kind::Text) {
                    return Err(syn::Error::new(
                        column.span(),
                        say(error::INDEX_METHOD_NOT_TEXT, &[&method.word(), column]),
                    ));
                }
            }
        }
        for condition in &group.condition {
            let (IndexTest::Eq(value) | IndexTest::Ne(value)) = &condition.test else {
                continue;
            };
            let kind = kind_of(&condition.field, fields, enums);
            check_value(&condition.field, value, &kind)?;
        }
    }
    Ok(())
}

fn kind_of<'a>(name: &Ident, fields: &[FieldDef], enums: &'a [EnumDef]) -> Kind<'a> {
    let Some(field) = fields.iter().find(|field| field.name == *name) else {
        return Kind::Other;
    };
    let field_type = field.column_type();
    if let FieldType::Enum(name) = &field_type {
        return enums
            .iter()
            .find(|known| known.name == *name)
            .map_or(Kind::Text, Kind::Enum);
    }
    match ColumnType::of_field(&field_type, None) {
        ColumnType::String | ColumnType::Text => Kind::Text,
        ColumnType::TinyInteger
        | ColumnType::SmallInteger
        | ColumnType::Integer
        | ColumnType::BigInteger
        | ColumnType::Unsigned
        | ColumnType::BigUnsigned => Kind::Integer,
        ColumnType::Float | ColumnType::Double | ColumnType::Decimal => Kind::Number,
        ColumnType::Boolean => Kind::Bool,
        _ => Kind::Other,
    }
}

fn check_value(field: &Ident, value: &IndexValue, kind: &Kind<'_>) -> Result<()> {
    let fits = match (kind, value) {
        (Kind::Text, IndexValue::Text(_))
        | (Kind::Integer, IndexValue::Integer(_))
        | (Kind::Number, IndexValue::Integer(_) | IndexValue::Float(_))
        | (Kind::Bool, IndexValue::Bool(_)) => true,
        (Kind::Enum(declared), value) => return check_enum_value(field, value, declared),
        _ => false,
    };
    if fits {
        return Ok(());
    }
    let refused = match kind {
        Kind::Other => error::INDEX_VALUE_NOT_COMPARED,
        _ => error::INDEX_VALUE_MISMATCH,
    };
    Err(syn::Error::new(field.span(), say(refused, &[field])))
}

fn check_enum_value(field: &Ident, value: &IndexValue, declared: &EnumDef) -> Result<()> {
    let values: Vec<String> = match declared.backing_type {
        EnumBackingType::Auto => declared.variants.iter().map(EnumVariant::db_str).collect(),
        _ => declared
            .variants
            .iter()
            .filter_map(EnumVariant::int_value)
            .map(|value| value.to_string())
            .collect(),
    };
    let given = match (&declared.backing_type, value) {
        (EnumBackingType::Auto, IndexValue::Text(value)) => value.clone(),
        (
            EnumBackingType::I8
            | EnumBackingType::I16
            | EnumBackingType::I32
            | EnumBackingType::I64,
            IndexValue::Integer(value),
        ) => value.to_string(),
        _ => {
            return Err(syn::Error::new(
                field.span(),
                say(error::INDEX_VALUE_MISMATCH, &[field]),
            ));
        }
    };
    if values.contains(&given) {
        return Ok(());
    }
    Err(syn::Error::new(
        field.span(),
        say(
            error::INDEX_VALUE_NOT_IN_ENUM,
            &[field, &given, &declared.name, &values.join(", ")],
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::ModelInput;

    fn with_meta(meta: &str) -> std::result::Result<(), String> {
        syn::parse_str::<ModelInput>(&format!(
            r#"Page, table: "pages", pk: id => i32,
            enums: {{ Kind: [Wiki = "WIKI", Blog = "BLOG"], Level: i32 [Low = 1, High = 2] }},
            {{ title: text, hits: int [required], price: float [required], shown: bool, day: date [required], kind: choice [enum(Kind), required], level: choice [enum(Level), required] }},
            meta: {{ {meta} }}"#
        ))
        .map(|_| ())
        .map_err(|error| error.to_string())
    }

    fn index(rest: &str) -> std::result::Result<(), String> {
        with_meta(&format!(r#"indexes: [{rest} as "i"]"#))
    }

    #[test]
    fn a_value_the_field_can_hold_is_accepted() {
        for test in [
            r#"title ne "x""#,
            "hits eq 0",
            "price eq 1",
            "price ne -1.5",
            "shown eq true",
            r#"kind eq "WIKI""#,
            "level ne 2",
            "day isnull",
            "id not_null",
        ] {
            assert_eq!(index(&format!("(title) where ({test})")), Ok(()), "{test}");
        }
    }

    #[test]
    fn a_value_the_field_cannot_hold_is_refused() {
        for (test, field) in [
            ("title eq 1", "title"),
            (r#"hits eq "1""#, "hits"),
            ("hits eq 1.5", "hits"),
            ("shown eq 1", "shown"),
            ("kind eq 1", "kind"),
            (r#"level eq "Low""#, "level"),
        ] {
            assert_eq!(
                index(&format!("(title) where ({test})")),
                Err(say(error::INDEX_VALUE_MISMATCH, &[&field])),
                "{test}"
            );
        }
        assert_eq!(
            index(r#"(title) where (day eq "2026-01-01")"#),
            Err(say(error::INDEX_VALUE_NOT_COMPARED, &[&"day"]))
        );
        assert_eq!(
            index(r#"(title) where (kind eq "Wiki")"#),
            Err(say(
                error::INDEX_VALUE_NOT_IN_ENUM,
                &[&"kind", &"Wiki", &"Kind", &"WIKI, BLOG"]
            ))
        );
    }

    #[test]
    fn a_search_is_on_a_text() {
        assert_eq!(index("(title) using contains"), Ok(()));
        for field in ["hits", "kind", "day"] {
            assert_eq!(
                index(&format!("({field}) using icontains")),
                Err(say(error::INDEX_METHOD_NOT_TEXT, &[&"icontains", &field]))
            );
        }
    }

    #[test]
    fn a_field_of_a_condition_is_declared() {
        assert_eq!(
            index("(title) where (other isnull)"),
            Err(say(error::META_UNKNOWN_FIELD, &[&"other"]))
        );
    }
}
