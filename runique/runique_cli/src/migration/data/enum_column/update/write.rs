use crate::migration::{data::column, types::ParsedColumn};

/// A column entering or leaving an enum, one direction of it: `from` is the
/// column as it is, `to` what it becomes. It is a change of type like
/// another, written as one, with the rest of its definition.
///
/// The enum a column enters exists by then, and the one it leaves goes
/// later: each has its own migration.
pub(crate) fn write(table: &str, from: &ParsedColumn, to: &ParsedColumn) -> String {
    column::update::write(table, from, to)
}
