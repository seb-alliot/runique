use super::ParsedFk;
use crate::migration::data::{
    column::rename::{RenameColumn, now},
    table::rename::RenameTable,
};

/// The key `key` of `table`, as its snapshot has it, once the `tables` and the
/// `columns` of the run are renamed: the database follows the columns the key
/// refers to. `None` when one of its own is renamed: its name holds the
/// column, so it is removed and added again.
pub(super) fn key_now(
    key: &ParsedFk,
    table: &str,
    tables: &[RenameTable],
    columns: &[RenameColumn],
) -> Option<ParsedFk> {
    let own = |rename: &RenameColumn| {
        rename.table == table && key.columns().any(|(from, _)| from == rename.from)
    };
    if columns.iter().any(own) {
        return None;
    }
    let to_table = tables
        .iter()
        .find(|rename| rename.from == key.to_table)
        .map_or(&key.to_table, |rename| &rename.to);
    let in_target: Vec<RenameColumn> = columns
        .iter()
        .filter(|rename| rename.table == *to_table)
        .cloned()
        .collect();
    let to_now = |column: &str| now(&in_target, column).to_string();
    Some(ParsedFk {
        to_table: to_table.clone(),
        to_column: to_now(&key.to_column),
        more_columns: key
            .more_columns
            .iter()
            .map(|(from, to)| (from.clone(), to_now(to)))
            .collect(),
        ..key.clone()
    })
}
