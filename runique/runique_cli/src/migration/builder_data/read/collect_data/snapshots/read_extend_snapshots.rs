use super::*;

/// The snapshots of `snapshots/runique/` as they are read: what the
/// project's `extend!{}` blocks added to the framework's tables, as last
/// applied, and whether each records the lengths of its columns.
pub(crate) fn read_extend_snapshots(migrations_path: &str) -> Result<Vec<SnapshotRead>> {
    extended_tables(migrations_path)
        .iter()
        .map(|table| read_snapshot(&extend_snapshot_file_path(migrations_path, table)))
        .collect()
}
