use runique_dsl::{
    array_literal,
    ast::{IndexTest, IndexValue},
};

use crate::migration::{
    data::text,
    types::{ColumnType, ParsedSchema},
};

/// Renames a value of the enum of `column`, as PostgreSQL does: in the values
/// of the column, its default and the conditions of indexes that compare it.
pub(crate) fn rename_value_of(schema: &mut ParsedSchema, column: &str, from: &str, to: &str) {
    for held in schema.columns.iter_mut().filter(|held| held.name == column) {
        for value in &mut held.enum_string_values {
            if value == from {
                *value = to.to_string();
            }
        }
        if held.default_value.as_deref() == Some(text(from).as_str()) {
            held.default_value = Some(text(to));
        }
        if held.col_type == ColumnType::EnumArray {
            held.default_value = held
                .default_value
                .as_deref()
                .map(|default| renamed_in_array(default, from, to));
        }
    }
    let conditions = schema
        .indexes
        .iter_mut()
        .flat_map(|index| &mut index.condition)
        .filter(|condition| condition.column == column);
    for condition in conditions {
        if let IndexTest::Eq(IndexValue::Text(value)) | IndexTest::Ne(IndexValue::Text(value)) =
            &mut condition.test
            && value == from
        {
            *value = to.to_string();
        }
    }
}

/// `default`, the one of an array as a definition writes it, with `to` in the
/// place of `from`.
fn renamed_in_array(default: &str, from: &str, to: &str) -> String {
    let values = syn::parse_str::<syn::LitStr>(default)
        .ok()
        .and_then(|written| array_literal::read(&written.value()));
    let Some(mut values) = values else {
        return default.to_string();
    };
    for value in values.iter_mut().filter(|value| *value == from) {
        *value = to.to_string();
    }
    text(&array_literal::write(&values))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_renamed_value_is_renamed_in_the_default_of_an_array() {
        for (default, expected) in [
            (r#"{"Roman","Essai"}"#, r#"{"Novel","Essai"}"#),
            (r#"{"Essai"}"#, r#"{"Essai"}"#),
            ("{}", "{}"),
        ] {
            assert_eq!(
                renamed_in_array(&text(default), "Roman", "Novel"),
                text(expected)
            );
        }
    }
}
