use super::DeleteKey;
use crate::migration::{
    data::{
        column::rename::RenameColumn,
        key::{key_identity, key_now},
        table::rename::RenameTable,
    },
    types::ParsedSchema,
};

/// The keys the snapshot has and the model has no more, once the `tables`
/// and the `columns` of the run are renamed: a key that only
/// changes its name is not removed. `named_for`: the name the table had
/// when its keys were named.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    tables: &[RenameTable],
    columns: &[RenameColumn],
    named_for: &str,
) -> Vec<DeleteKey> {
    let declared: Vec<String> = current.foreign_keys.iter().map(key_identity).collect();
    previous
        .foreign_keys
        .iter()
        .filter(|key| {
            key_now(key, &current.table_name, tables, columns)
                .is_none_or(|now| !declared.contains(&key_identity(&now)))
        })
        .map(|key| DeleteKey {
            table: current.table_name.clone(),
            key: key.clone(),
            named_for: named_for.to_string(),
            target_at_run: key.to_table.clone(),
        })
        .collect()
}
