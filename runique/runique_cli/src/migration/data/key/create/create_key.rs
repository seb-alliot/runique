use crate::migration::types::ParsedFk;

/// A foreign key to add to the table `table`.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateKey {
    pub table: String,
    pub key: ParsedFk,
}
