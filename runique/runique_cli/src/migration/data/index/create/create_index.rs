use crate::migration::types::ParsedIndex;

/// An index to create on the table `table`.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateIndex {
    pub table: String,
    pub index: ParsedIndex,
}
