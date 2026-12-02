use crate::migration::types::ParsedColumn;

/// The column `name` of the table `table` to redefine: as it was, as it is.
#[derive(Clone, Debug, PartialEq)]
pub struct UpdateColumn {
    pub table: String,
    pub name: String,
    pub from: ParsedColumn,
    pub to: ParsedColumn,
}
