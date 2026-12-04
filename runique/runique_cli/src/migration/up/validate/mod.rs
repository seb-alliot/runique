//! `migration up` 3: the status read again, once the database took the run.
use anyhow::Result;

use crate::{
    migration::utils::migration_status::{self, MigrationFile, MigrationStatus},
    utils::Refusal,
};

/// The migrations that get the end of their application.
pub(super) struct ValidateUp {
    pub(super) to_finish: Vec<String>,
}

/// `migration up` 3: reads the status a second time, by the address the
/// crate was given, the master's connection being closed. Only a migration
/// the database applied whose files are not finished gets its end.
pub(super) async fn validate(url: &str, migrations_path: &str) -> Result<ValidateUp> {
    let db = sea_orm::Database::connect(url).await.map_err(|e| {
        anyhow::Error::new(Refusal::new(
            runique_i18n::keys::cli::master::error::DATABASE_UNREACHABLE,
            [e],
        ))
    })?;
    let read = migration_status::read(&db, migrations_path).await;
    let _ = db.close().await;
    Ok(ValidateUp {
        to_finish: not_finished(read?),
    })
}

/// The `NotFinished` migrations of `files`, in the order of `lib.rs`: its
/// mark leaves a migration then, and not before.
fn not_finished(files: Vec<MigrationFile>) -> Vec<String> {
    files
        .into_iter()
        .filter_map(|file| match file.status {
            MigrationStatus::NotFinished => Some(file.name),
            MigrationStatus::NeverApplied
            | MigrationStatus::NotAppliedHere
            | MigrationStatus::Finished
            | MigrationStatus::Unknown => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_migration_applied_and_not_finished_gets_its_end() {
        let files = [
            ("m1", MigrationStatus::Finished),
            ("m2", MigrationStatus::NotFinished),
            ("m3", MigrationStatus::NeverApplied),
            ("m4", MigrationStatus::NotAppliedHere),
            ("m5", MigrationStatus::Unknown),
            ("m6", MigrationStatus::NotFinished),
        ]
        .map(|(name, status)| MigrationFile {
            name: name.to_string(),
            status,
        });
        assert_eq!(not_finished(files.to_vec()), ["m2", "m6"]);
        assert!(not_finished(Vec::new()).is_empty());
    }
}
