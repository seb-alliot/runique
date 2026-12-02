use crate::migration::types::ParsedFk;

/// A foreign key to remove from the table `table`. `named_for`: the name
/// the table had when the key was named.
#[derive(Clone, Debug, PartialEq)]
pub struct DeleteKey {
    pub table: String,
    pub key: ParsedFk,
    pub named_for: String,
}
