use super::DeleteTable;
use crate::migration::types::ParsedSchema;

/// Every table of the framework starts with this.
pub(crate) const FRAMEWORK_TABLE_PREFIX: &str = "eihwaz_";

/// The tables to drop: the ones Runique migrated (`snapshots`, the snapshots
/// of `snapshots/tables/`) that no scanned model produces any more, by name.
/// A table of the framework is never dropped, nor one of `kept`: the paused
/// tables, and the former name of a table this run renames.
pub fn find(
    snapshots: Vec<ParsedSchema>,
    schemas: &[ParsedSchema],
    kept: &[String],
) -> Vec<DeleteTable> {
    let mut dropped: Vec<DeleteTable> = snapshots
        .into_iter()
        .filter(|snapshot| {
            !snapshot.table_name.starts_with(FRAMEWORK_TABLE_PREFIX)
                && !kept.contains(&snapshot.table_name)
                && !schemas.iter().any(|s| s.table_name == snapshot.table_name)
        })
        .map(|table| DeleteTable { table })
        .collect();
    dropped.sort_by(|a, b| a.table.table_name.cmp(&b.table.table_name));
    dropped
}
