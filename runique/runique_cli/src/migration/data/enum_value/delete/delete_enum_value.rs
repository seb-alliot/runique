use crate::migration::types::EnumPlace;

/// A value to remove from an enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteEnumValue {
    pub enum_name: String,
    pub value: String,
    /// The value its rows take, when the models merge it into one the enum
    /// already had (`Roman [changed_from: "Poesie"]`). `None`: nothing was
    /// declared, and a column that uses the enum stops the run.
    pub change_to: Option<String>,
    /// Every column that uses the enum.
    pub places: Vec<EnumPlace>,
}
