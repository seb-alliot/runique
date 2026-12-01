use crate::migration::types::ParsedSchema;

/// A `model!{}` read for migrations: its table, and the tables of its list
/// fields (`checkbox` / `multichoice`).
pub struct ParsedModel {
    /// The model's snake_case name.
    pub name: String,
    pub schema: ParsedSchema,
    pub lists: Vec<ParsedSchema>,
    pub managed: bool,
    /// What `renamed_from` declares, as (former table, table): the model's
    /// own table, and the table of each list field, which is named after
    /// both and so follows either rename.
    pub renames: Vec<(String, String)>,
}
