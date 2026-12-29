use crate::migration::data::{column::ParsedColumn, index::ParsedIndex, key::ParsedFk};

/// A table schema as reconstructed by the AST parsers (from a `model!{}` DSL
/// source or a generated SeaORM snapshot). Feeds the diff engine that decides
/// what a migration needs to change.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParsedSchema {
    pub table_name: String,
    pub primary_key: Option<ParsedColumn>,
    /// The names of the `columns` the primary key is made of when it has
    /// several, in its order; `primary_key` is then `None`.
    pub key_columns: Vec<String>,
    pub columns: Vec<ParsedColumn>,
    pub foreign_keys: Vec<ParsedFk>,
    pub indexes: Vec<ParsedIndex>,
    /// The extensions of PostgreSQL it needs, those of its indexes included.
    pub extensions: Vec<String>,
}

impl ParsedSchema {
    /// The groups of columns no two rows share: the primary key when it has
    /// several, and the unique indexes that hold every row. What a key of several columns may
    /// refer to.
    pub(crate) fn unique_groups(&self) -> Vec<Vec<String>> {
        let key = (!self.key_columns.is_empty()).then(|| self.key_columns.clone());
        key.into_iter()
            .chain(
                self.indexes
                    .iter()
                    .filter(|index| index.unique && index.is_plain())
                    .map(|index| index.columns.clone()),
            )
            .collect()
    }
}
