use crate::migration::{builder_data::read::treat::NameChange, types::ParsedSchema};

/// The declared renames that hold, as (former table, table): the
/// former name has a snapshot and no model any more, and the new name has no
/// snapshot yet. Same guard as a column's `renamed_from`: once applied, or
/// when it never matched, the declaration does nothing.
pub(super) fn find(
    declared: &[NameChange],
    schemas: &[ParsedSchema],
    paused: &[String],
    snapshots: &[ParsedSchema],
) -> Vec<(String, String)> {
    let has_snapshot = |table: &str| snapshots.iter().any(|s| s.table_name == table);
    declared
        .iter()
        .filter(|change| {
            has_snapshot(&change.from)
                && !has_snapshot(&change.to)
                && !paused.contains(&change.from)
                && !schemas.iter().any(|s| s.table_name == change.from)
        })
        .map(|change| (change.from.clone(), change.to.clone()))
        .collect()
}
