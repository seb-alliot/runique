/// A column of the table `table` to rename.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameColumn {
    pub table: String,
    pub from: String,
    pub to: String,
}
