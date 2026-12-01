use super::statement::statement;
use crate::migration::{data::index::guarded, types::ParsedIndex};

/// `guard_for`: see `guarded`.
pub(crate) fn write(table: &str, guard_for: Option<&str>, index: &ParsedIndex) -> String {
    guarded(
        table,
        guard_for,
        index,
        statement(table, &index.name, &index.columns, index.unique),
    )
}
