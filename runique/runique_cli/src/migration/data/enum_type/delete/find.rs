use super::DeleteEnumType;
use crate::migration::{types::ParsedSchema, utils::enum_name_of};

/// The enum types that go with `table`, a table to drop: one per enum
/// column, in the order of its columns, with the values the column holds.
/// The type itself is only dropped once nothing uses it any more
/// (`execute`).
pub(crate) fn find(table: &ParsedSchema) -> Vec<DeleteEnumType> {
    table
        .columns
        .iter()
        .filter(|column| !column.enum_string_values.is_empty())
        .map(|column| DeleteEnumType {
            name: enum_name_of(column),
            values: column.enum_string_values.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::types::ParsedColumn;

    fn column(name: &str, enum_name: Option<&str>, values: &[&str]) -> ParsedColumn {
        ParsedColumn {
            name: name.into(),
            enum_name: enum_name.map(str::to_string),
            enum_string_values: values.iter().map(|value| (*value).to_string()).collect(),
            ..ParsedColumn::default()
        }
    }

    #[test]
    fn each_enum_column_gives_its_type_in_the_order_of_the_columns() {
        let table = ParsedSchema {
            table_name: "books".into(),
            columns: vec![
                column("title", None, &[]),
                column("Kind", None, &["Big", "Small"]),
                column("style", Some("Genre"), &["Roman"]),
                column("other_style", Some("Genre"), &["Roman"]),
            ],
            ..ParsedSchema::default()
        };
        let deleted = |name: &str, values: &[&str]| DeleteEnumType {
            name: name.into(),
            values: values.iter().map(|value| (*value).to_string()).collect(),
        };
        assert_eq!(
            find(&table),
            [
                deleted("kind", &["Big", "Small"]),
                deleted("genre", &["Roman"]),
                deleted("genre", &["Roman"]),
            ]
        );
    }

    #[test]
    fn a_table_without_an_enum_column_gives_nothing() {
        let table = ParsedSchema {
            columns: vec![column("title", None, &[])],
            ..ParsedSchema::default()
        };
        assert!(find(&table).is_empty());
        assert!(find(&ParsedSchema::default()).is_empty());
    }
}
