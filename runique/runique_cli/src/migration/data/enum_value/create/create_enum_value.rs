/// A value to add to an enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateEnumValue {
    pub enum_name: String,
    pub value: String,
}
