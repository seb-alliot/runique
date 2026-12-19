use super::ParsedFk;
use crate::migration::data::{column::rename::RenameColumn, table::rename::RenameTable};

/// The key `key` of a snapshot as the renamed tables of the run leave it.
/// `None` when its own column is among the `columns` renamed in its table:
/// its name holds the column, so it is removed and added again.
pub(super) fn key_now(
    key: &ParsedFk,
    tables: &[RenameTable],
    columns: &[RenameColumn],
) -> Option<ParsedFk> {
    if columns.iter().any(|rename| rename.from == key.from_column) {
        return None;
    }
    let target = tables.iter().find(|rename| rename.from == key.to_table);
    Some(ParsedFk {
        to_table: target.map_or_else(|| key.to_table.clone(), |rename| rename.to.clone()),
        ..key.clone()
    })
}
