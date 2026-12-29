//! A foreign key for the tests.

#[cfg(test)]
pub(crate) fn sample_key() -> crate::migration::types::ParsedFk {
    use crate::migration::types::{FkAction, ParsedFk};
    ParsedFk {
        from_column: "author_id".into(),
        to_table: "authors".into(),
        to_column: "id".into(),
        more_columns: Vec::new(),
        on_delete: FkAction::Cascade,
        on_update: FkAction::NoAction,
        name: None,
    }
}
