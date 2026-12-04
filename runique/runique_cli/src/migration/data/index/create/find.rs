use super::CreateIndex;
use crate::migration::{
    data::index::{index_identity, rename::RenameIndex},
    types::ParsedSchema,
    utils::{brought_in_line, not_in},
};

/// The indexes the model has and the snapshot has not, those `renamed`
/// aside: an index that only changes its name is not created.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    renamed: &[RenameIndex],
) -> Vec<CreateIndex> {
    let in_line = brought_in_line(&previous.indexes, renamed.iter().map(RenameIndex::sides));
    not_in(&current.indexes, &in_line, index_identity)
        .into_iter()
        .map(|index| CreateIndex {
            table: current.table_name.clone(),
            index,
        })
        .collect()
}
