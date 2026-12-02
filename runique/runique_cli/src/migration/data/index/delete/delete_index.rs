use crate::migration::types::ParsedIndex;

/// An index to drop from the table `table`. `named_for`: the name the table
/// had when the index was named.
#[derive(Clone, Debug, PartialEq)]
pub struct DeleteIndex {
    pub table: String,
    pub index: ParsedIndex,
    pub named_for: String,
}
