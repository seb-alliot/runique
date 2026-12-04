use std::collections::HashSet;

use super::key_identity;
use crate::migration::types::ParsedFk;

/// The keys of `keys` that `other` doesn't hold, told apart by what makes a
/// key the same key (`key_identity`), in the order of `keys`.
pub(super) fn not_in(keys: &[ParsedFk], other: &[ParsedFk]) -> Vec<ParsedFk> {
    let known: HashSet<String> = other.iter().map(key_identity).collect();
    keys.iter()
        .filter(|fk| !known.contains(&key_identity(fk)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{data::key::sample_key, types::FkAction};

    // The same column to the same target with another action is another key.
    #[test]
    fn a_key_is_missing_when_its_column_its_target_or_an_action_differs() {
        let key = sample_key();
        let other_action = ParsedFk {
            on_delete: FkAction::SetNull,
            ..key.clone()
        };
        let other_column = ParsedFk {
            from_column: "editor_id".into(),
            ..key.clone()
        };
        let keys = [key.clone(), other_action.clone(), other_column.clone()];

        assert_eq!(
            not_in(&keys, std::slice::from_ref(&key)),
            [other_action, other_column]
        );
        assert!(not_in(&keys, &keys).is_empty());
        assert_eq!(not_in(&keys, &[]), keys);
    }
}
