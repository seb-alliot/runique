use crate::migration::{builder_data::read::treat::NameChange, data::enum_column::EnumPlace};

/// An enum the database knows by its values, declared once in a model or an
/// `extend!{}` block and used by one or several columns. An enum stored as
/// an integer is not one of them: the database only sees a number.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedEnum {
    /// The name of its type under PostgreSQL, as a migration writes it: the
    /// declared one in lowercase, or the one of `as` in quotes.
    pub name: String,
    /// The values as they are stored, in the order they are declared in.
    pub values: Vec<String>,
    /// Where it is used. Read from the models: a snapshot doesn't hold them.
    pub places: Vec<EnumPlace>,
    /// The `changed_from` of its values, from the former stored value to the
    /// value. Read from the models: a snapshot doesn't hold them.
    pub changes: Vec<NameChange>,
}
