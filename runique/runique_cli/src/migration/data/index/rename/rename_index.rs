use crate::migration::types::ParsedIndex;

/// An index of the table `table` that changes its name: as it is in the
/// database, as it is named now. `named_for`: the name the table had when
/// the index was named.
#[derive(Clone, Debug, PartialEq)]
pub struct RenameIndex {
    pub table: String,
    pub from: ParsedIndex,
    pub to: ParsedIndex,
    pub named_for: String,
}

impl RenameIndex {
    /// The index as its snapshot holds it, then as the model declares it
    /// now.
    pub(crate) fn sides(&self) -> (ParsedIndex, ParsedIndex) {
        (self.from.clone(), self.to.clone())
    }
}
