use super::{UpdateColumn, redefined::redefined};
use crate::migration::{
    data::column::{Columns, rename::RenameColumn},
    types::ParsedColumn,
};

/// As it was and as it is, for every column of `table` that is in both
/// schemas and redefined. A column that takes the name another one left is
/// compared as the renamed column it is.
pub(crate) fn find(
    table: &str,
    prev_cols: &Columns<'_>,
    curr_cols: &Columns<'_>,
    renamed: &[RenameColumn],
) -> Vec<UpdateColumn> {
    let update = |from: ParsedColumn, to: &ParsedColumn| UpdateColumn {
        table: table.to_string(),
        name: to.name.clone(),
        from,
        to: to.clone(),
    };
    let mut modified: Vec<UpdateColumn> = curr_cols
        .iter()
        .filter(|(name, _)| !renamed.iter().any(|rename| rename.to == **name))
        .filter_map(|(name, curr)| {
            let prev = prev_cols.get(name)?;
            redefined(prev, curr).then(|| update((*prev).clone(), curr))
        })
        .collect();
    // A renamed column is compared to what it was under its former name. It
    // joins the list under its new name: the rename is written first, so the
    // modification, and its undoing, find the column as it is called by then.
    for rename in renamed {
        if let (Some(prev), Some(curr)) = (
            prev_cols.get(rename.from.as_str()),
            curr_cols.get(rename.to.as_str()),
        ) && redefined(prev, curr)
        {
            let was = ParsedColumn {
                name: rename.to.clone(),
                ..(*prev).clone()
            };
            modified.push(update(was, curr));
        }
    }
    modified
}
