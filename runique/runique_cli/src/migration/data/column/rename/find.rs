use super::RenameColumn;
use crate::migration::data::column::Columns;

/// A column of `table` renamed, through the explicit `changed_from` hint. A
/// rename is ONE operation: the old and the new names are left out of what
/// is dropped and added, so the migration writes a RENAME COLUMN (no data
/// loss). The old name must exist in the snapshot and be gone from the
/// model, and the new name must be genuinely new — otherwise the hint is
/// stale and the column falls back to add and drop.
pub(crate) fn find(
    table: &str,
    prev_cols: &Columns<'_>,
    curr_cols: &Columns<'_>,
) -> Vec<RenameColumn> {
    let mut renamed: Vec<RenameColumn> = Vec::new();
    for (new_name, curr) in curr_cols {
        if let Some(old) = curr.changed_from.as_deref()
            && prev_cols.contains_key(old)
            && !curr_cols.contains_key(old)
            && !prev_cols.contains_key(*new_name)
        {
            renamed.push(RenameColumn {
                table: table.to_string(),
                from: old.to_string(),
                to: new_name.to_string(),
            });
        }
    }
    renamed
}
