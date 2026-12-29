use super::DeleteIndex;
use crate::migration::{
    data::{
        column::rename::RenameColumn,
        index::{redefined, rename::RenameIndex},
    },
    types::ParsedSchema,
};

/// The indexes the snapshot has and the model has no more, those `renamed`
/// aside: an index that only changes its name is not dropped. One redefined
/// under its name is.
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
            redefined(index, previous, current, columns)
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
