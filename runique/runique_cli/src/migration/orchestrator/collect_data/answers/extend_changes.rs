use super::{Diff, table_changes::table_changes};
use crate::migration::{
    builder_data::read::{ReadState, apply::compared::compared_extensions},
    types::{Changes, ParsedSchema},
};

/// The block and the `Changes` of every extended framework table that has
/// something to migrate, from what the variants answered.
pub(super) fn extend_changes(state: &ReadState, diff: &Diff) -> Vec<(ParsedSchema, Changes)> {
    compared_extensions(state)
        .into_iter()
        .map(|(_, block)| {
            let changes = table_changes(&block.table_name, diff);
            (block, changes)
        })
        .filter(|(_, changes)| !changes.is_empty())
        .collect()
}
