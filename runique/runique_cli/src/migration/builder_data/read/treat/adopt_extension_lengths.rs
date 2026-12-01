use super::adopt_lengths;
use crate::migration::{
    builder_data::read::collect_data::snapshots::SnapshotRead, types::ParsedSchema,
};

/// The snapshots of the extended tables, ready to be compared: one that
/// doesn't record lengths takes those of the block of its table. A snapshot
/// whose block is gone is left as it is.
pub(crate) fn adopt_extension_lengths(
    snapshots: Vec<SnapshotRead>,
    extensions: &[ParsedSchema],
) -> Vec<ParsedSchema> {
    snapshots
        .into_iter()
        .map(|read| {
            let mut schema = read.schema;
            if !read.records_lengths
                && let Some(block) = extensions
                    .iter()
                    .find(|block| block.table_name == schema.table_name)
            {
                adopt_lengths(&mut schema, block);
            }
            schema
        })
        .collect()
}
