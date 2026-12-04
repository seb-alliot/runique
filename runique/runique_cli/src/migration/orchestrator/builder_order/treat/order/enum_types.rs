use super::*;
use crate::migration::utils::enum_name_of;

/// The enum types that go with the dropped table `table`, among those the
/// variant `delete` found (`found`): one per enum column, in the order of
/// the columns.
pub(super) fn enum_types(table: &ParsedSchema, found: &[DeleteEnumType]) -> Vec<DeleteEnumType> {
    table
        .columns
        .iter()
        .filter(|column| !column.enum_string_values.is_empty())
        .filter_map(|column| {
            let name = enum_name_of(column);
            found.iter().find(|deleted| deleted.name == name).cloned()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropped_table_takes_the_types_of_its_own_enum_columns() {
        let enum_column = |name: &str, enum_name: &str| ParsedColumn {
            name: name.into(),
            enum_name: Some(enum_name.into()),
            enum_string_values: vec!["A".into()],
            ..ParsedColumn::default()
        };
        let table = ParsedSchema {
            table_name: "books".into(),
            columns: vec![
                ParsedColumn {
                    name: "title".into(),
                    ..ParsedColumn::default()
                },
                enum_column("style", "Genre"),
                enum_column("other_style", "Genre"),
            ],
            ..ParsedSchema::default()
        };
        let deleted = |name: &str| DeleteEnumType {
            name: name.into(),
            values: vec!["A".into()],
        };
        // What the variant found for every dropped table of the run.
        let found = [deleted("status"), deleted("genre"), deleted("genre")];

        assert_eq!(
            enum_types(&table, &found),
            [deleted("genre"), deleted("genre")]
        );
        assert!(enum_types(&table, &[]).is_empty());
        assert!(enum_types(&ParsedSchema::default(), &found).is_empty());
    }
}
