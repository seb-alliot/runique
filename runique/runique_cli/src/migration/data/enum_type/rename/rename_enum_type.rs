/// An enum type to rename.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameEnumType {
    pub from: String,
    pub to: String,
}

impl RenameEnumType {
    /// Its former name, then its name.
    pub(crate) fn sides(&self) -> (&str, &str) {
        (&self.from, &self.to)
    }
}
