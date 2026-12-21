use super::ParsedFk;

/// A foreign key that says what it said and changes its name: the table it
/// belongs to or the table it points to was renamed, constraint names holding
/// both, or the model gives it another one.
#[derive(Debug, Clone, PartialEq)]
pub struct RenamedKey {
    /// The name of the key in the database, then the one it takes.
    pub old_name: String,
    pub name: String,
    /// The name its target had before the run.
    pub old_target: String,
    /// The key as the model declares it now.
    pub key: ParsedFk,
    /// The target's name at the moment this migration runs: still its old one
    /// when the target is renamed later in the same run. The key follows the
    /// table once it is renamed.
    pub target_at_run: String,
}
