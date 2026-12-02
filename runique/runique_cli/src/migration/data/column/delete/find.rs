use super::DeleteColumn;
use crate::migration::{
    data::column::{Columns, rename::RenameColumn},
    types::ParsedSchema,
};

/// The columns of the snapshot the model has no more, the renamed ones
/// aside, in the order of the snapshot. `table` is the name the table has
/// now.
pub(crate) fn find(
    table: &str,
    previous: &ParsedSchema,
    curr_cols: &Columns<'_>,
    renamed: &[RenameColumn],
) -> Vec<DeleteColumn> {
    previous
        .columns
        .iter()
        .filter(|c| !c.ignored)
        .filter(|c| !curr_cols.contains_key(c.name.as_str()))
        .filter(|c| !renamed.iter().any(|rename| rename.from == c.name))
        .map(|c| DeleteColumn {
            table: table.to_string(),
            column: c.clone(),
        })
        .collect()
}
