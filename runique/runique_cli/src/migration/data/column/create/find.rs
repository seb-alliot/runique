use super::CreateColumn;
use crate::migration::data::column::{Columns, rename::RenameColumn};

/// The columns of the model of `table` the snapshot doesn't have, the
/// renamed ones aside.
pub(crate) fn find(
    table: &str,
    prev_cols: &Columns<'_>,
    curr_cols: &Columns<'_>,
    renamed: &[RenameColumn],
) -> Vec<CreateColumn> {
    curr_cols
        .values()
        .filter(|c| !prev_cols.contains_key(c.name.as_str()))
        .filter(|c| !renamed.iter().any(|rename| rename.to == c.name))
        .map(|c| CreateColumn {
            table: table.to_string(),
            column: (*c).clone(),
        })
        .collect()
}
