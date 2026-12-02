use crate::migration::types::ParsedColumn;

/// A column to remove from the table `table`, whole: turned round, it is
/// what adds the column again.
#[derive(Clone, Debug, PartialEq)]
pub struct DeleteColumn {
    pub table: String,
    pub column: ParsedColumn,
}
