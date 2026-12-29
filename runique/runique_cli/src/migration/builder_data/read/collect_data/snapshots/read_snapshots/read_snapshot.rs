use crate::migration::builder_data::read::collect_data::snapshots::*;

/// A snapshot as it is read: its table, and whether it records the lengths
/// of its columns.
pub(crate) fn read_snapshot(path: &str) -> Result<SnapshotRead> {
    Ok(SnapshotRead {
        schema: parse_create_file(path)?,
        records_lengths: records_lengths(path)?,
    })
}
