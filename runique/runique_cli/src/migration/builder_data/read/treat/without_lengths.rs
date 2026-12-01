use crate::migration::builder_data::read::collect_data::snapshots::SnapshotRead;

/// The tables whose snapshot was written before column lengths were
/// recorded.
pub(crate) fn without_lengths(snapshots: &[SnapshotRead]) -> Vec<String> {
    snapshots
        .iter()
        .filter(|read| !read.records_lengths)
        .map(|read| read.schema.table_name.clone())
        .collect()
}
