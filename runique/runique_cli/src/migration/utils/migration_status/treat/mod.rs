use super::{MigrationFile, MigrationStatus, collect_data::CollectMigrationStatus};

/// Each migration with its status.
pub(super) struct TreatMigrationStatus {
    pub(super) files: Vec<MigrationFile>,
}

impl CollectMigrationStatus {
    /// Gives each migration its status, by the three facts.
    pub(super) fn treat(self) -> TreatMigrationStatus {
        let files = self
            .facts
            .into_iter()
            .map(|facts| MigrationFile {
                status: match (facts.in_lib, facts.in_database, facts.marked) {
                    (true, false, true) => MigrationStatus::NeverApplied,
                    (true, false, false) => MigrationStatus::NotAppliedHere,
                    (true, true, true) => MigrationStatus::NotFinished,
                    (true, true, false) => MigrationStatus::Finished,
                    (false, _, _) => MigrationStatus::Unknown,
                },
                name: facts.name,
            })
            .collect();
        TreatMigrationStatus { files }
    }
}
