use crate::migration::types::ParsedFk;

/// What makes a key the same key: its column, its target and its actions. A
/// key whose action changes is another key, dropped and added again.
pub(super) fn key_identity(fk: &ParsedFk) -> String {
    format!(
        "{}->{}:{}:{:?}:{:?}",
        fk.from_column, fk.to_table, fk.to_column, fk.on_delete, fk.on_update
    )
}
