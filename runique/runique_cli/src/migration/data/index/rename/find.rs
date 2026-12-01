use crate::migration::types::{ParsedIndex, ParsedSchema};

/// The indexes named after the former name of a renamed table: an index of
/// `previous` with the same columns under another name in `current`, as (as
/// it is in the database, as it is named now). `previous` then holds it
/// under its new name.
pub(crate) fn find(
    previous: &mut ParsedSchema,
    current: &ParsedSchema,
) -> Vec<(ParsedIndex, ParsedIndex)> {
    let mut indexes = Vec::new();
    for at in 0..previous.indexes.len() {
        let old = previous.indexes[at].clone();
        if current.indexes.iter().any(|idx| idx.name == old.name) {
            continue;
        }
        let Some(new) = current.indexes.iter().find(|idx| {
            idx.columns == old.columns
                && idx.unique == old.unique
                && !previous.indexes.iter().any(|p| p.name == idx.name)
        }) else {
            continue;
        };
        previous.indexes[at].name = new.name.clone();
        indexes.push((old, new.clone()));
    }
    indexes
}
