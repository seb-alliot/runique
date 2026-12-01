mod launch_crate;

pub(crate) use launch_crate::launch_crate;

use crate::master::crate_dir;
use anyhow::{Context, Result};
use runique_i18n::{t, tf};
use std::path::Path;

/// `cargo run` on the migration crate behind `migrations_path`, from the
/// project root: a relative SQLite path resolves as the app's. `url` is the
/// address of the project's database that answered the master.
async fn launch(migrations_path: &str, args: &[&str], url: &str) -> Result<()> {
    let migration_dir = crate_dir(migrations_path);
    println!(
        "{}",
        tf(
            runique_i18n::keys::cli::migrate::info::RUNNING,
            &[args[0], migration_dir]
        )
    );

    let mut command = tokio::process::Command::new("cargo");
    command
        .arg("run")
        .arg("--manifest-path")
        .arg(Path::new(migration_dir).join("Cargo.toml"))
        .arg("--")
        .args(args);
    // The crate reads `DATABASE_URL` and nothing else, while the app also
    // takes the `DB_*` keys and falls back on them: the address that answered
    // the master is handed over, so both use the same database.
    // Through the crate's environment, never as an argument: the URL holds the
    // password, and arguments can be read by every user of the machine.
    command.env("DATABASE_URL", url);
    let status = command
        .status()
        .await
        .with_context(|| t(runique_i18n::keys::cli::migrate::error::CARGO_MISSING).into_owned())?;

    if !status.success() {
        let code = format!("{:?}", status.code());
        anyhow::bail!(
            "{}",
            tf(
                runique_i18n::keys::cli::migrate::error::FAILED,
                &[args[0], code.as_str()]
            )
        );
    }
    Ok(())
}
