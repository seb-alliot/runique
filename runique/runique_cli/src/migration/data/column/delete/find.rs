use crate::migration::{
    data::column::Columns,
    types::{ParsedColumn, ParsedSchema},
};

/// The columns of the snapshot the model has no more, the renamed ones
/// aside, in the order of the snapshot.
pub(crate) fn find(
    previous: &ParsedSchema,
    curr_cols: &Columns<'_>,
    renamed: &[(String, String)],
) -> Vec<ParsedColumn> {
    previous
        .columns
        .iter()
        .filter(|c| !c.ignored)
        .filter(|c| !curr_cols.contains_key(c.name.as_str()))
        .filter(|c| !renamed.iter().any(|(old, _)| *old == c.name))
        .cloned()
        .collect()
}
