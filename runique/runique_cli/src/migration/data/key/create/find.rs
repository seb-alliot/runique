use super::CreateKey;
use crate::migration::{
    data::{
        column::rename::RenameColumn,
        key::{key_identity, key_now},
        table::rename::RenameTable,
    },
    types::{ParsedFk, ParsedSchema},
    utils::not_in,
};

/// The keys the model has and the snapshot has not, once the `tables` and
/// the `columns` of the run are renamed: a key that only changes its name is
/// not created.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    tables: &[RenameTable],
    columns: &[RenameColumn],
) -> Vec<CreateKey> {
    let kept: Vec<ParsedFk> = previous
        .foreign_keys
        .iter()
        .filter_map(|key| key_now(key, &current.table_name, tables, columns))
        .collect();
    not_in(&current.foreign_keys, &kept, key_identity)
        .into_iter()
        .map(|key| CreateKey {
            table: current.table_name.clone(),
            key,
        })
        .collect()
}
