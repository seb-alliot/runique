use crate::migration::{
    builder_data::rename::RenameFound,
    types::{EnumStorage, ParsedSchema},
    utils::{enum_name_of, rename_value_of},
};

/// `previous`, the snapshot of a table, with its enums as the database has
/// them when the migration of the table runs: under the names `renamed`
/// gives them. Where an enum is an object of the database (`storage`), its
/// renamed values, the defaults and the conditions of indexes that use them
/// have changed too; kept as
/// text, they change after the tables.
pub(crate) fn following_renamed_enums(
    previous: &ParsedSchema,
    renamed: &RenameFound,
    storage: EnumStorage,
) -> ParsedSchema {
    let types = renamed.enum_types();
    let mut previous = previous.clone();
    let mut columns: Vec<(String, String)> = Vec::new();
    for column in &mut previous.columns {
        if column.enum_string_values.is_empty() {
            continue;
        }
        let mut name = enum_name_of(column);
        if let Some(rename) = types.iter().find(|rename| rename.from == name) {
            name = rename.to.clone();
            column.enum_name = Some(name.clone());
        }
        columns.push((column.name.clone(), name));
    }
    if storage == EnumStorage::Text {
        return previous;
    }
    for (column, name) in columns {
        for rename in renamed.enum_values(&name) {
            rename_value_of(&mut previous, &column, &rename.from, &rename.to);
        }
    }
    previous
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        builder_data::rename::Rename,
        data::{enum_type::rename::RenameEnumType, enum_value::rename::RenameEnumValue, text},
        types::ParsedColumn,
    };

    #[test]
    fn the_names_follow_everywhere_and_the_values_where_an_enum_is_an_object() {
        let column = |name: &str, default: &str| ParsedColumn {
            name: name.into(),
            enum_name: Some("genre".into()),
            enum_string_values: vec!["Roman".into(), "Essai".into()],
            default_value: Some(text(default)),
            ..ParsedColumn::default()
        };
        let previous = ParsedSchema {
            table_name: "books".into(),
            columns: vec![column("first", "Roman"), column("second", "Essai")],
            ..ParsedSchema::default()
        };
        let renamed = RenameFound(vec![
            Rename::EnumType(RenameEnumType {
                from: "genre".into(),
                to: "style".into(),
            }),
            Rename::EnumValue(RenameEnumValue {
                enum_name: "style".into(),
                from: "Roman".into(),
                to: "Novel".into(),
                places: Vec::new(),
            }),
        ]);
        let found = |storage| -> Vec<(String, Vec<String>, String)> {
            following_renamed_enums(&previous, &renamed, storage)
                .columns
                .into_iter()
                .map(|column| {
                    (
                        column.enum_name.unwrap(),
                        column.enum_string_values,
                        column.default_value.unwrap(),
                    )
                })
                .collect()
        };
        let held = |value: &str, default: &str| {
            (
                "style".to_string(),
                vec![value.to_string(), "Essai".to_string()],
                text(default),
            )
        };

        assert_eq!(
            found(EnumStorage::Database),
            [held("Novel", "Novel"), held("Novel", "Essai")]
        );
        assert_eq!(
            found(EnumStorage::Text),
            [held("Roman", "Roman"), held("Roman", "Essai")]
        );
    }
}
