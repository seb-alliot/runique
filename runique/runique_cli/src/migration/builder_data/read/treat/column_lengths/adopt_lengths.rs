use crate::migration::types::ParsedSchema;

/// Gives `previous`, a snapshot written before column lengths were
/// recorded, the lengths `current` declares: it doesn't know them, so
/// upgrading never produces a length migration on its own.
pub(crate) fn adopt_lengths(previous: &mut ParsedSchema, current: &ParsedSchema) {
    for col in &mut previous.columns {
        if let Some(cur) = current.columns.iter().find(|c| c.name == col.name) {
            col.max_length = cur.max_length;
        }
    }
}
