use crate::migration::types::ParsedFk;

/// A foreign key to remove from the table `table`. `named_for`: the name
/// the table had when the key was named. `target_at_run`: the name the table
/// it points to has when its migration runs, another one when that table is
/// renamed in the run.
#[derive(Clone, Debug, PartialEq)]
pub struct DeleteKey {
    pub table: String,
    pub key: ParsedFk,
    pub named_for: String,
    pub target_at_run: String,
}
