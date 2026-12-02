use super::DeleteIndex;
use crate::migration::{
    data::index::{not_in, rename::RenameIndex},
    types::ParsedSchema,
    utils::brought_in_line,
};

/// The indexes the snapshot has and the model has no more, those `renamed`
/// aside: an index that only changes its name is not dropped. `named_for`:
/// the name the table had when its indexes were named.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    renamed: &[RenameIndex],
    named_for: &str,
) -> Vec<DeleteIndex> {
    let sides: Vec<_> = renamed.iter().map(RenameIndex::sides).collect();
    let in_line = brought_in_line(&previous.indexes, &sides);
    not_in(&in_line, &current.indexes)
        .into_iter()
        .map(|index| DeleteIndex {
            table: current.table_name.clone(),
            index,
            named_for: named_for.to_string(),
        })
        .collect()
}
