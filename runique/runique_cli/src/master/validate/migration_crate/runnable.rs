use crate::master::crate_dir;
use crate::utils::Refusal;
use anyhow::Result;
use std::path::Path;

/// Refuses a path with no migration crate behind it. A run the power cut
/// short is not refused here: the command takes it back itself, before it
/// reads anything.
pub(crate) fn runnable(migrations_path: &str) -> Result<()> {
    let migration_dir = crate_dir(migrations_path);
    // Checked first: cargo's own error for a wrong path is a raw "manifest
    // path does not exist".
    if !Path::new(migration_dir).join("Cargo.toml").is_file() {
        return Err(Refusal::new(
            runique_i18n::keys::cli::migrate::error::CRATE_MISSING,
            [migration_dir],
        )
        .into());
    }
    Ok(())
}
