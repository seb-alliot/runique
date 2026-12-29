use runique_dsl::ast::IndexGroup;

use crate::migration::{builder_data::read::treat::*, types::ParsedCondition};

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
    let parsed = |group: &IndexGroup, unique: bool| -> ParsedIndex {
        let columns: Vec<String> = group.columns.iter().map(|f| model.column_of(f)).collect();
        let name = group.name.clone().unwrap_or_else(|| {
            let columns = columns.join("_");
            if unique {
                format!("{table}_{columns}_uniq")
            } else {
                format!("idx_{table}_{columns}")
            }
        });
        ParsedIndex {
            name,
            columns,
            unique,
            condition: group
                .condition
                .iter()
                .map(|condition| ParsedCondition {
                    column: model.column_of(&condition.field),
                    test: condition.test.clone(),
                })
                .collect(),
            method: group.method.clone(),
        }
    };
    let mut indexes = Vec::new();
    let mut extensions: Vec<String> = Vec::new();
    if let Some(meta) = &model.meta {
        indexes.extend(meta.unique_together.iter().map(|group| parsed(group, true)));
        indexes.extend(meta.indexes.iter().map(|group| parsed(group, false)));
        let needed = indexes
            .iter()
            .filter_map(|index| index.method.as_ref()?.extension());
        for name in meta.extensions.iter().map(String::as_str).chain(needed) {
            if !extensions.iter().any(|known| known == name) {
                extensions.push(name.to_string());
            }
        }
    }

    // One index per foreign key, as Django does: joins and ON DELETE
    // read it, and Postgres/SQLite never create one by themselves (MySQL
    // drops its implicit one once this exists). Skipped when the primary key,
    // a unique column or a declared index already starts with its columns: one
    // with a condition or made to search doesn't count.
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
            || indexes
                .iter()
                .any(|i: &ParsedIndex| i.is_plain() && i.columns.starts_with(&from));
        if !covered {
            indexes.push(ParsedIndex {
                name: format!("idx_{}_{}", table, from.join("_")),
                columns: from,
                ..ParsedIndex::default()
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
        extensions,
    }
}
