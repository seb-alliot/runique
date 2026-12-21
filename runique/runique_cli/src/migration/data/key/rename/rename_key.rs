use crate::migration::types::RenamedKey;

/// A foreign key of the table `table` that changes its name: a table its
/// name holds was renamed, or the model names it otherwise.
#[derive(Clone, Debug, PartialEq)]
pub struct RenameKey {
    pub table: String,
    pub key: RenamedKey,
}
