/// A table to rename.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameTable {
    pub from: String,
    pub to: String,
}

impl RenameTable {
    /// Its former name, then its name.
    pub(crate) fn sides(&self) -> (&str, &str) {
        (&self.from, &self.to)
    }
}
