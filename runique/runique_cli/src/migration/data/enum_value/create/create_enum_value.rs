use crate::migration::types::EnumPlace;

/// A value to add to an enum.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateEnumValue {
    pub enum_name: String,
    pub value: String,
    /// The values the enum had before: what `down` lets the rows on this one
    /// take.
    pub former_values: Vec<String>,
    /// Every column that used the enum before, named as they were.
    pub places: Vec<EnumPlace>,
}
