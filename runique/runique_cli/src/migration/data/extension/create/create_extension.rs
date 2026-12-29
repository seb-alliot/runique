/// An extension to create, which the table `table` needs.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateExtension {
    pub table: String,
    pub name: String,
}
