use super::ParsedFk;

/// A foreign key that says what it said and changes its name, because the
/// table it belongs to or the table it points to was renamed: constraint
/// names hold both table names.
#[derive(Debug, Clone, PartialEq)]
pub struct RenamedKey {
    /// The key's table and target when the key got its current name.
    pub old_table: String,
    pub old_target: String,
    /// The key as the model declares it now.
    pub key: ParsedFk,
    /// The target's name at the moment this migration runs: still its old one
    /// when the target is renamed later in the same run. The key follows the
    /// table once it is renamed.
    pub target_at_run: String,
}
