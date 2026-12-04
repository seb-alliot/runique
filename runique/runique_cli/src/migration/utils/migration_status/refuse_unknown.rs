use anyhow::Result;

use super::{MigrationFile, MigrationStatus};
use crate::utils::Refusal;

/// Refuses every migration of status `Unknown` among `files`, all named at
/// once: the database is not the one of this project. The same refusal for
/// every command that reads the status.
pub(crate) fn refuse_unknown(files: &[MigrationFile]) -> Result<()> {
    let unknown: Vec<&str> = files
        .iter()
        .filter_map(|file| match file.status {
            MigrationStatus::Unknown => Some(file.name.as_str()),
            MigrationStatus::NeverApplied
            | MigrationStatus::NotAppliedHere
            | MigrationStatus::NotFinished
            | MigrationStatus::Finished => None,
        })
        .collect();
    if unknown.is_empty() {
        return Ok(());
    }
    Err(Refusal::new(
        runique_i18n::keys::cli::makemigrations::error::APPLIED_UNKNOWN,
        [unknown.join("\n  ")],
    )
    .into())
}
