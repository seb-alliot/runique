use crate::migration::builder_data::read::collect_data::snapshots::*;

/// The snapshots of `snapshots/runique/` as they are read: what the
/// project's `extend!{}` blocks added to the framework's tables, as last
/// applied, and whether each records the lengths of its columns. One that
/// can't be read is noted in `unreadable`, and the reading goes on.
pub(crate) fn read_extend_snapshots(
    migrations_path: &str,
    unreadable: &mut Vec<anyhow::Error>,
) -> Vec<SnapshotRead> {
    let mut found = Vec::new();
    for table in extended_tables(migrations_path) {
        match read_snapshot(&extend_snapshot_file_path(migrations_path, &table)) {
            Ok(read) => found.push(read),
            Err(reason) => unreadable.push(reason),
        }
    }
    found
}
