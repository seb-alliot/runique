/// An enum type to create, with its values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateEnumType {
    pub name: String,
    pub values: Vec<String>,
}
