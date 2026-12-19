mod launch_crate;
mod migration_record;
mod run_migrator;

use std::path::Path;

use anyhow::{Context, Result};
pub(crate) use launch_crate::launch_crate;
pub(crate) use run_migrator::run_migrator;
use runique_i18n::tf;

use crate::{
    master::crate_dir,
    migration::utils::given_values::{self, GivenValue},
    utils::Refusal,
};

/// `cargo run` on the migration crate behind `migrations_path`, from the
/// project root: a relative SQLite path resolves as the app's. `url` is the
/// address of the project's database that answered the master, `given` the
/// values typed for `migration down`.
async fn launch(
    migrations_path: &str,
    args: &[&str],
    url: &str,
    given: &[GivenValue],
) -> Result<()> {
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
    command.env(given_values::VARIABLE, given_values::to_text(given)?);
    let status = command
        .status()
        .await
        .with_context(|| Refusal::bare(runique_i18n::keys::cli::migrate::error::CARGO_MISSING))?;

    if !status.success() {
        let code = format!("{:?}", status.code());
        return Err(Refusal::new(
            runique_i18n::keys::cli::migrate::error::FAILED,
            [args[0], code.as_str()],
        )
        .into());
    }
    Ok(())
}
