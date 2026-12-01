use crate::master::crate_dir;
use anyhow::Result;
use runique_i18n::tf;
use std::path::Path;

/// Refuses what cannot run: a path with no migration crate behind it, or a
/// crate a `makemigrations` cut short left half written.
pub(in crate::master) fn runnable(migrations_path: &str) -> Result<()> {
    let migration_dir = crate_dir(migrations_path);
    // Checked first: cargo's own error for a wrong path is a raw "manifest
    // path does not exist".
    if !Path::new(migration_dir).join("Cargo.toml").is_file() {
        anyhow::bail!(
            "{}",
            tf(
                runique_i18n::keys::cli::migrate::error::CRATE_MISSING,
                &[migration_dir]
            )
        );
    }

    // A `makemigrations` the power cut short left files it will take back:
    // nothing of them is applied. Refused, not repaired: this command writes
    // no file, the one that wrote them puts them right.
    for dir in [migration_dir, migrations_path] {
        if crate::atomic::interrupted(Path::new(dir)) {
            anyhow::bail!(
                "{}",
                tf(runique_i18n::keys::cli::migrate::error::INTERRUPTED, &[dir])
            );
        }
    }
    Ok(())
}
