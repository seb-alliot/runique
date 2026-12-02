/// An enum type to delete, with its values: turned round, it is what creates
/// the type again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteEnumType {
    pub name: String,
    pub values: Vec<String>,
}
