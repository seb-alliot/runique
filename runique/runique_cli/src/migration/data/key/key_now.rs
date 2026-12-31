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
    (!columns.iter().any(own)).then(|| key_followed(key, table, tables, columns))
}

/// The key `key` of `table`, as its snapshot has it, once the `tables` and the
/// `columns` of the run are renamed, its own columns included.
pub(super) fn key_followed(
    key: &ParsedFk,
    table: &str,
    tables: &[RenameTable],
    columns: &[RenameColumn],
) -> ParsedFk {
    let to_table = tables
        .iter()
        .find(|rename| rename.from == key.to_table)
        .map_or(&key.to_table, |rename| &rename.to);
    let renamed_in = |table: &str| -> Vec<RenameColumn> {
        columns
            .iter()
            .filter(|rename| rename.table == table)
            .cloned()
            .collect()
    };
    let (in_table, in_target) = (renamed_in(table), renamed_in(to_table));
    let from_now = |column: &str| now(&in_table, column).to_string();
    let to_now = |column: &str| now(&in_target, column).to_string();
    ParsedFk {
        from_column: from_now(&key.from_column),
        to_table: to_table.clone(),
        to_column: to_now(&key.to_column),
        more_columns: key
            .more_columns
            .iter()
            .map(|(from, to)| (from_now(from), to_now(to)))
            .collect(),
        ..key.clone()
    }
}
