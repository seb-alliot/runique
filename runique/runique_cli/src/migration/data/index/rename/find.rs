use super::RenameIndex;
use crate::migration::types::ParsedSchema;

/// The indexes named after the former name of a renamed table: an index of
/// `previous` with the same columns under another name in `current`. A new
/// name is taken once. `named_for` is the name `previous` has, the one the
/// table had when its indexes were named.
pub(crate) fn find(previous: &ParsedSchema, current: &ParsedSchema) -> Vec<RenameIndex> {
    let mut indexes: Vec<RenameIndex> = Vec::new();
    for old in &previous.indexes {
        if current.indexes.iter().any(|idx| idx.name == old.name) {
            continue;
        }
        let Some(new) = current.indexes.iter().find(|idx| {
            idx.columns == old.columns
                && idx.unique == old.unique
                && !previous.indexes.iter().any(|p| p.name == idx.name)
                && !indexes.iter().any(|taken| taken.to.name == idx.name)
        }) else {
            continue;
        };
        indexes.push(RenameIndex {
            table: current.table_name.clone(),
            from: old.clone(),
            to: new.clone(),
            named_for: previous.table_name.clone(),
        });
    }
    indexes
}
