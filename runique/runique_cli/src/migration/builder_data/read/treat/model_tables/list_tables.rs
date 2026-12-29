use crate::migration::builder_data::read::treat::*;

/// The table of each list field (`checkbox` / `multichoice`): one row per
/// value chosen, `(owner_id, value)` unique, deleted with its owner. Named
/// `{owner table}_{field}`: owner and field together, so two models, or two
/// fields of one model, using the same enum never share it.
pub(crate) fn list_tables(model: &ModelInput, owner: &ParsedSchema) -> Vec<ParsedSchema> {
    let Some(owner_pk) = owner.primary_key.as_ref() else {
        return Vec::new();
    };
    model
        .lists
        .iter()
        .map(|decl| {
            let table = format!("{}_{}", owner.table_name, decl.name);
            let enum_ref = decl.attrs.iter().find_map(|a| match a {
                FormFieldAttr::EnumRef(id) => Some(id.clone()),
                _ => None,
            });
            let ty = enum_ref.map_or(FieldType::String, FieldType::Enum);
            let (enum_name, enum_string_values) = enum_values(&ty, &model.enums);
            let enum_changes = enum_changes(&ty, &model.enums);
            let column = |name: &str, col_type: ColumnType| ParsedColumn {
                name: name.to_string(),
                col_type,
                ..ParsedColumn::default()
            };
            ParsedSchema {
                primary_key: Some(ParsedColumn {
                    name: "id".to_string(),
                    col_type: ColumnType::BigInteger,
                    ..ParsedColumn::default()
                }),
                columns: vec![
                    column("owner_id", owner_pk.col_type),
                    ParsedColumn {
                        enum_name,
                        enum_string_values,
                        enum_changes,
                        ..column("value", col_type(&ty, &model.enums))
                    },
                ],
                key_columns: Vec::new(),
                foreign_keys: vec![ParsedFk {
                    from_column: "owner_id".to_string(),
                    to_table: owner.table_name.clone(),
                    to_column: owner_pk.name.clone(),
                    more_columns: Vec::new(),
                    on_delete: FkAction::Cascade,
                    on_update: FkAction::NoAction,
                    name: None,
                }],
                indexes: vec![
                    ParsedIndex {
                        name: format!("{table}_owner_id_value_uniq"),
                        columns: vec!["owner_id".to_string(), "value".to_string()],
                        unique: true,
                        ..ParsedIndex::default()
                    },
                    ParsedIndex {
                        name: format!("idx_{table}_value_owner_id"),
                        columns: vec!["value".to_string(), "owner_id".to_string()],
                        unique: false,
                        ..ParsedIndex::default()
                    },
                ],
                table_name: table,
                extensions: Vec::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENUMS: &str = "enums: { Genre: [Roman, Policier] },";

    fn model(pk: &str, fields: &str) -> ModelInput {
        syn::parse_str(&format!(
            r#"T, table: "t", pk: id => {pk}, {ENUMS} {{ {fields} }}"#
        ))
        .unwrap()
    }

    fn owner(model: &ModelInput) -> ParsedSchema {
        model_to_parsed_schema(model)
    }

    fn lists(pk: &str, fields: &str) -> Vec<ParsedSchema> {
        let model = model(pk, fields);
        list_tables(&model, &owner(&model))
    }

    #[test]
    fn a_list_field_has_its_own_table_with_an_id_of_its_own() {
        let tables = lists("i32", "genres: checkbox [enum(Genre)]");
        assert_eq!(tables.len(), 1);
        let table = &tables[0];
        assert_eq!(table.table_name, "t_genres");
        assert_eq!(
            table.primary_key,
            Some(ParsedColumn {
                name: "id".into(),
                col_type: ColumnType::BigInteger,
                ..ParsedColumn::default()
            })
        );
    }

    #[test]
    fn its_columns_are_the_owner_and_the_value() {
        let owner_type = |pk: &str| {
            let table = lists(pk, "genres: checkbox [enum(Genre)]").remove(0);
            (
                table.columns[0].name.clone(),
                table.columns[0].col_type,
                table.columns[1].name.clone(),
                table.columns[1].col_type,
                table.columns.len(),
            )
        };
        assert_eq!(
            owner_type("i32"),
            (
                "owner_id".into(),
                ColumnType::Integer,
                "value".into(),
                ColumnType::String,
                2
            )
        );
        assert_eq!(owner_type("i64").1, ColumnType::BigInteger);
    }

    #[test]
    fn its_key_and_indexes_say_the_owner_and_the_value() {
        let table = lists("i32", "genres: checkbox [enum(Genre)]").remove(0);
        assert_eq!(
            table.foreign_keys,
            [ParsedFk {
                from_column: "owner_id".into(),
                to_table: "t".into(),
                to_column: "id".into(),
                more_columns: Vec::new(),
                on_delete: FkAction::Cascade,
                on_update: FkAction::NoAction,
                name: None,
            }]
        );
        assert_eq!(
            table.indexes,
            [
                ParsedIndex {
                    name: "t_genres_owner_id_value_uniq".into(),
                    columns: vec!["owner_id".into(), "value".into()],
                    unique: true,
                    ..ParsedIndex::default()
                },
                ParsedIndex {
                    name: "idx_t_genres_value_owner_id".into(),
                    columns: vec!["value".into(), "owner_id".into()],
                    unique: false,
                    ..ParsedIndex::default()
                },
            ]
        );
    }

    #[test]
    fn each_list_field_has_a_table_after_both_names() {
        let tables = lists(
            "i32",
            "a: checkbox [enum(Genre)], b: multichoice [enum(Genre)]",
        );
        let names: Vec<&str> = tables.iter().map(|t| t.table_name.as_str()).collect();
        assert_eq!(names, ["t_a", "t_b"]);
    }

    #[test]
    fn a_model_without_a_list_field_has_no_list_table() {
        assert!(lists("i32", "title: text [required]").is_empty());
    }

    #[test]
    fn an_owner_without_a_primary_key_has_no_list_table() {
        let model = model("i32", "genres: checkbox [enum(Genre)]");
        let keyless = ParsedSchema {
            primary_key: None,
            ..owner(&model)
        };
        assert!(list_tables(&model, &keyless).is_empty());
        assert_eq!(list_tables(&model, &owner(&model)).len(), 1);
    }
}
