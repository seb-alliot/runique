use crate::migration::{builder_data::read::treat::NameChange, types::ParsedSchema};

/// A `model!{}` read for migrations: its table, and the tables of its list
/// fields (`checkbox` / `multichoice`).
#[derive(Debug)]
pub struct ParsedModel {
    /// The model's snake_case name.
    pub name: String,
    pub schema: ParsedSchema,
    /// The column of each field that has one, primary key included.
    pub columns: Vec<(String, String)>,
    pub lists: Vec<ParsedSchema>,
    pub managed: bool,
    /// What `changed_from` declares, from the former table to the table: the model's
    /// own table, and the table of each list field, which is named after
    /// both and so follows either rename.
    pub renames: Vec<NameChange>,
}
