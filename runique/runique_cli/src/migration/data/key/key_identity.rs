use crate::migration::types::ParsedFk;

/// What makes a key the same key: its columns, its target and its actions. A
/// key whose action changes is another key, dropped and added again. Not its
/// name: a key named otherwise is renamed.
pub(super) fn key_identity(fk: &ParsedFk) -> String {
    format!(
        "{}->{}:{}:{:?}:{:?}",
        fk.from_columns().join(","),
        fk.to_table,
        fk.to_columns().join(","),
        fk.on_delete,
        fk.on_update
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{data::key::sample_key, types::FkAction, utils::not_in};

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
            not_in(&keys, std::slice::from_ref(&key), key_identity),
            [other_action, other_column]
        );
        assert!(not_in(&keys, &keys, key_identity).is_empty());
        assert_eq!(not_in(&keys, &[], key_identity), keys);
    }
}
