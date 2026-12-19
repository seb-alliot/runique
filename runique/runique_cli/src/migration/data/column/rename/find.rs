use super::RenameColumn;
use crate::migration::{data::column::Columns, utils::valid_renames};

/// The columns of `table` renamed, through the explicit `changed_from`
/// hints that hold (`valid_renames`). A rename is ONE operation: the old and
/// the new names are left out of what is dropped and added, so the migration
/// writes a RENAME COLUMN (no data loss). A hint that doesn't hold is stale,
/// and the column falls back to add and drop.
pub(crate) fn find(
    table: &str,
    prev_cols: &Columns<'_>,
    curr_cols: &Columns<'_>,
) -> Vec<RenameColumn> {
    valid_renames(
        curr_cols.iter().filter_map(|(name, column)| {
            let former = column.changed_from.clone()?;
            Some((former, name.to_string()))
        }),
        |column| prev_cols.contains_key(column),
        |column| curr_cols.contains_key(column),
    )
    .into_iter()
    .map(|(from, to)| RenameColumn {
        table: table.to_string(),
        from,
        to,
    })
    .collect()
}
