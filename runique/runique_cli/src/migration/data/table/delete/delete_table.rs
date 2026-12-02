use crate::migration::types::ParsedSchema;

/// A table to drop, whole, as its snapshot holds it: turned round, it is
/// what creates the table again.
#[derive(Clone, Debug, PartialEq)]
pub struct DeleteTable {
    pub table: ParsedSchema,
}
