use crate::migration::{paths::snapshot_file_path, types::ParsedSchema};
use std::path::Path;

/// The declared renames (`declared`: former table, table) that hold: the
/// former name has a snapshot and no model any more, and the new name has no
/// snapshot yet. Same guard as a column's `renamed_from`: once applied, or
/// when it never matched, the declaration does nothing.
pub(super) fn find(
    declared: &[(String, String)],
    schemas: &[ParsedSchema],
    paused: &[String],
    migrations_path: &str,
) -> Vec<(String, String)> {
    let has_snapshot =
        |table: &str| Path::new(&snapshot_file_path(migrations_path, table)).exists();
    declared
        .iter()
        .filter(|(old, new)| {
            has_snapshot(old)
                && !has_snapshot(new)
                && !paused.contains(old)
                && !schemas.iter().any(|s| s.table_name == *old)
        })
        .cloned()
        .collect()
}
