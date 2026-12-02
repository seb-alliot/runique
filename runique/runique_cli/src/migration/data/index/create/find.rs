use super::CreateIndex;
use crate::migration::{
    data::index::{not_in, rename::RenameIndex},
    types::ParsedSchema,
    utils::brought_in_line,
};

/// The indexes the model has and the snapshot has not, those `renamed`
/// aside: an index that only changes its name is not created.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    renamed: &[RenameIndex],
) -> Vec<CreateIndex> {
    let sides: Vec<_> = renamed.iter().map(RenameIndex::sides).collect();
    let in_line = brought_in_line(&previous.indexes, &sides);
    not_in(&current.indexes, &in_line)
        .into_iter()
        .map(|index| CreateIndex {
            table: current.table_name.clone(),
            index,
        })
        .collect()
}
