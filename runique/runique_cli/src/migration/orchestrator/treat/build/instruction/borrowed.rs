use crate::migration::types::ParsedFk;

/// The keys of a cycle the way their writing takes them: each with the name
/// of the table it starts from.
pub(super) fn borrowed(keys: &[(String, ParsedFk)]) -> Vec<(&str, &ParsedFk)> {
    keys.iter()
        .map(|(table, key)| (table.as_str(), key))
        .collect()
}
