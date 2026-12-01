use crate::migration::data::enum_column::EnumPlace;

/// An enum the database knows by its values, declared once in a model or an
/// `extend!{}` block and used by one or several columns. An enum stored as
/// an integer is not one of them: the database only sees a number.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedEnum {
    /// The name the database gives it: the declared one in lowercase, which
    /// is the name of its type under PostgreSQL.
    pub name: String,
    /// The values as they are stored, in the order they are declared in.
    pub values: Vec<String>,
    /// Where it is used. Read from the models: a snapshot doesn't hold them.
    pub places: Vec<EnumPlace>,
}
