use crate::migration::types::ParsedColumn;

/// A column to add to the table `table`.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateColumn {
    pub table: String,
    pub column: ParsedColumn,
}
