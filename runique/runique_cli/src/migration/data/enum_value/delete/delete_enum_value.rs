/// A value to remove from an enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteEnumValue {
    pub enum_name: String,
    pub value: String,
}
