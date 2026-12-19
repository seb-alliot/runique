use super::DeleteIndex;
use crate::migration::{
    data::{
        column::rename::RenameColumn,
        index::{left_behind, rename::RenameIndex},
    },
    types::ParsedSchema,
};

/// The indexes the snapshot has and the model has no more, those `renamed`
/// aside: an index that only changes its name is not dropped. One left
/// behind by the `columns` renamed is.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    renamed: &[RenameIndex],
    columns: &[RenameColumn],
) -> Vec<DeleteIndex> {
    previous
        .indexes
        .iter()
        .filter(|index| {
            left_behind(index, &current.indexes, columns)
                || !(current.indexes.iter().any(|now| now.name == index.name)
                    || renamed.iter().any(|rename| rename.from.name == index.name))
        })
        .cloned()
        .map(|index| DeleteIndex {
            table: current.table_name.clone(),
            index,
        })
        .collect()
}
