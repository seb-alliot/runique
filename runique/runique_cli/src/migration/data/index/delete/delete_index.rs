use crate::migration::types::ParsedIndex;

/// An index to drop from the table `table`.
#[derive(Clone, Debug, PartialEq)]
pub struct DeleteIndex {
    pub table: String,
    pub index: ParsedIndex,
}
