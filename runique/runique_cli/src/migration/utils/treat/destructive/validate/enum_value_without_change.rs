use anyhow::Result;

use crate::{
    migration::{
        builder_data::{
            delete::{Delete, DeleteAnswer},
            read::{ReadState, treat::db_columns},
        },
        utils::enum_name_of,
    },
    utils::Refusal,
};

/// Refuses the run when a value leaves an enum that a column still uses and
/// the models don't say which value its rows take (`changed_from` on that
/// value): Runique doesn't guess what becomes of data. A value no column
/// uses goes as it is. `--force` doesn't lift this refusal. `state` is the
/// one the question per table left: a table set aside doesn't count.
pub(crate) fn enum_value_without_change(state: &ReadState, delete: &DeleteAnswer) -> Result<()> {
    for (_, couple) in &delete.0 {
        let Delete::EnumValue(removed) = couple else {
            continue;
        };
        if removed.change_to.is_some() {
            continue;
        }
        let used_by: Vec<String> = state
            .models
            .iter()
            .chain(&state.extensions)
            .flat_map(|schema| {
                db_columns(schema)
                    .into_iter()
                    .filter(|column| {
                        !column.enum_string_values.is_empty()
                            && enum_name_of(column) == removed.enum_name
                    })
                    .map(|column| format!("{}.{}", schema.table_name, column.name))
            })
            .collect();
        if !used_by.is_empty() {
            return Err(Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::ENUM_VALUE_WITHOUT_CHANGE,
                [
                    removed.value.clone(),
                    removed.enum_name.clone(),
                    used_by.join(", "),
                    removed.value.clone(),
                ],
            )
            .about_enum(&removed.enum_name)
            .into());
        }
    }
    Ok(())
}
