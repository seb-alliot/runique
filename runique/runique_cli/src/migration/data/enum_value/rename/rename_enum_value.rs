use crate::migration::types::EnumPlace;

/// A value of an enum to rename, once for the enum: `places` are every
/// column that uses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameEnumValue {
    pub enum_name: String,
    pub from: String,
    pub to: String,
    pub places: Vec<EnumPlace>,
}
