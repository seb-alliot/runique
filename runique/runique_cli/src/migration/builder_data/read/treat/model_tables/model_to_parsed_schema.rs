use crate::migration::builder_data::read::treat::*;

pub(crate) fn model_to_parsed_schema(model: &ModelInput) -> ParsedSchema {
    let primary_key = model.pk.one().map(|pk| ParsedColumn {
        name: pk.column.clone(),
        col_type: ColumnType::of_pk(pk.ty),
        ..ParsedColumn::default()
    });
    let key_columns: Vec<String> = model
        .pk
        .several()
        .iter()
        .map(|field| model.column_of(field))
        .collect();

    let columns: Vec<ParsedColumn> = model
        .form_fields
        .iter()
        .map(|decl| decl_to_column(decl, &model.enums))
        .collect();

    let foreign_keys: Vec<ParsedFk> = model
        .relations
        .iter()
        .filter_map(|rel| match rel {
            RelationDef::BelongsTo {
                model: target,
                via,
                to,
                on_delete,
                on_update,
                name,
            } => {
                // The target's module name, and the fields `to` names there;
                // `treat_models` swaps in its real table and columns.
                let to = to
                    .iter()
                    .map(ToString::to_string)
                    .chain(to.is_empty().then(|| "id".to_string()));
                let mut columns = via.iter().map(|field| model.column_of(field)).zip(to);
                let (from_column, to_column) = columns.next()?;
                Some(ParsedFk {
                    from_column,
                    to_table: snake_case(&target.to_string()),
                    to_column,
                    more_columns: columns.collect(),
                    on_delete: *on_delete,
                    on_update: *on_update,
                    name: name.clone(),
                })
            }
            _ => None,
        })
        .collect();

    let table = model.table.clone();
    let names = |fields: &[syn::Ident]| -> Vec<String> {
        fields.iter().map(|f| model.column_of(f)).collect()
    };
    let mut indexes = Vec::new();
    if let Some(meta) = &model.meta {
        for group in &meta.unique_together {
            let columns = names(&group.columns);
            indexes.push(ParsedIndex {
                name: group
                    .name
                    .clone()
                    .unwrap_or_else(|| format!("{}_{}_uniq", table, columns.join("_"))),
                columns,
                unique: true,
            });
        }
        for group in &meta.indexes {
            let columns = names(&group.columns);
            indexes.push(ParsedIndex {
                name: group
                    .name
                    .clone()
                    .unwrap_or_else(|| format!("idx_{}_{}", table, columns.join("_"))),
                columns,
                unique: false,
            });
        }
    }

    // One index per foreign key, as Django does: joins and ON DELETE
    // read it, and Postgres/SQLite never create one by themselves (MySQL
    // drops its implicit one once this exists). Skipped when the primary key,
    // a unique column or a declared index already starts with its columns.
    for fk in &foreign_keys {
        let from: Vec<String> = fk.own_columns().into_iter().map(String::from).collect();
        let key = match &primary_key {
            Some(pk) => std::slice::from_ref(&pk.name),
            None => key_columns.as_slice(),
        };
        let covered = key.starts_with(&from)
            || columns
                .iter()
                .any(|c| c.unique && from == [c.name.as_str()])
            || indexes.iter().any(|i| i.columns.starts_with(&from));
        if !covered {
            indexes.push(ParsedIndex {
                name: format!("idx_{}_{}", table, from.join("_")),
                columns: from,
                unique: false,
            });
        }
    }

    ParsedSchema {
        table_name: table,
        primary_key,
        key_columns,
        columns,
        foreign_keys,
        indexes,
    }
}
