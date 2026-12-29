use super::CreateIndex;
use crate::migration::{
    data::{
        column::rename::RenameColumn,
        index::{index_identity, redefined, rename::RenameIndex},
    },
    types::{ParsedIndex, ParsedSchema},
    utils::{brought_in_line, not_in},
};

/// The indexes the model has and the snapshot has not, those `renamed`
/// aside: an index that only changes its name is not created. One redefined
/// under its name is created again.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    renamed: &[RenameIndex],
    columns: &[RenameColumn],
) -> Vec<CreateIndex> {
    let staying: Vec<ParsedIndex> = previous
        .indexes
        .iter()
        .filter(|index| !redefined(index, previous, current, columns))
        .cloned()
        .collect();
    let in_line = brought_in_line(&staying, renamed.iter().map(RenameIndex::sides));
    not_in(&current.indexes, &in_line, index_identity)
        .into_iter()
        .map(|index| CreateIndex {
            table: current.table_name.clone(),
            index,
        })
        .collect()
}
