use crate::migration::types::ParsedSchema;

/// A table to create, with its columns, its keys and its indexes.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateTable {
    pub table: ParsedSchema,
}
