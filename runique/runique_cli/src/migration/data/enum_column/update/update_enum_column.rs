use crate::migration::types::ParsedColumn;

/// The column `column` of the table `table` that enters the enum
/// `enum_name` or leaves it: as it was, as it is.
#[derive(Clone, Debug, PartialEq)]
pub struct UpdateEnumColumn {
    pub table: String,
    pub column: String,
    pub enum_name: String,
    pub from: ParsedColumn,
    pub to: ParsedColumn,
}
