use super::{MigrationFile, treat::TreatMigrationStatus};

/// The statuses, none refused.
pub(super) struct ValidateMigrationStatus {
    pub(super) files: Vec<MigrationFile>,
}

impl TreatMigrationStatus {
    /// Nothing is refused here: a command refuses the `Unknown` it meets.
    pub(super) fn validate(self) -> ValidateMigrationStatus {
        ValidateMigrationStatus { files: self.files }
    }
}
