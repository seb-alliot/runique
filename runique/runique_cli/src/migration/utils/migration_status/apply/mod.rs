use super::{MigrationFile, validate::ValidateMigrationStatus};

/// What the reading gives the command that asked.
pub(super) struct ApplyMigrationStatus {
    pub(super) files: Vec<MigrationFile>,
}

impl ValidateMigrationStatus {
    pub(super) fn apply(self) -> ApplyMigrationStatus {
        ApplyMigrationStatus { files: self.files }
    }
}
