use super::RenameIndex;
use crate::migration::{data::column::rename::RenameColumn, types::ParsedSchema};

/// The indexes named after the former name of a renamed table: an index of
/// `previous` that differs from it by its name alone in `current`. A new
/// name is taken once. One with a column among the `columns` renamed is left
/// to what is created and deleted.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    columns: &[RenameColumn],
) -> Vec<RenameIndex> {
    let mut indexes: Vec<RenameIndex> = Vec::new();
    for old in &previous.indexes {
        if current.indexes.iter().any(|idx| idx.name == old.name)
            || columns.iter().any(|rename| old.names(&rename.from))
        {
            continue;
        }
        let Some(new) = current.indexes.iter().find(|idx| {
            idx.columns == old.columns
                && idx.unique == old.unique
                && idx.condition == old.condition
                && idx.method == old.method
                && !previous.indexes.iter().any(|p| p.name == idx.name)
                && !indexes.iter().any(|taken| taken.to.name == idx.name)
        }) else {
            continue;
        };
        indexes.push(RenameIndex {
            table: current.table_name.clone(),
            from: old.clone(),
            to: new.clone(),
        });
    }
    indexes
}
