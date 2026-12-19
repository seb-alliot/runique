use super::ParsedIndex;
use crate::migration::data::column::{self, rename::RenameColumn};

/// True when a column of `index`, an index of the snapshot, takes another
/// name among `columns` and leaves its own to another column: the index
/// follows its column, and the model (`declared`) has under its name an
/// index of other columns.
pub(super) fn left_behind(
    index: &ParsedIndex,
    declared: &[ParsedIndex],
    columns: &[RenameColumn],
) -> bool {
    let now = index
        .columns
        .iter()
        .map(|name| column::rename::now(columns, name));
    declared.iter().any(|other| {
        other.name == index.name && !now.clone().eq(other.columns.iter().map(String::as_str))
    }) && index
        .columns
        .iter()
        .any(|name| column::rename::now(columns, name) != name)
}
