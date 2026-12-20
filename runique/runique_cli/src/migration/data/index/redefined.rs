use super::ParsedIndex;
use crate::migration::data::column::{self, rename::RenameColumn};

/// True when the model (`declared`) has, under the name of `index`, an index
/// of the snapshot, another index: other columns, once those renamed among
/// `columns` are followed, or another uniqueness. A name the model gives
/// (`as "..."`) says nothing of either, and a column that takes the name of
/// another leaves its index behind.
pub(super) fn redefined(
    index: &ParsedIndex,
    declared: &[ParsedIndex],
    columns: &[RenameColumn],
) -> bool {
    let now = index
        .columns
        .iter()
        .map(|name| column::rename::now(columns, name));
    declared.iter().any(|other| {
        other.name == index.name
            && (other.unique != index.unique
                || !now.clone().eq(other.columns.iter().map(String::as_str)))
    })
}
