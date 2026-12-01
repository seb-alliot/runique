//! The master of the commands that work on a project's database: what has
//! to hold before any of them starts, read once and the same way for all.
//! Its steps, each in its folder: it reads the project (`collect_data`: the
//! keys of `.env`, cargo's description), makes of it what the commands need
//! (`treat`: the features of `runique`, the type of `Pk`), refuses two
//! engines that differ (`validate`), then connects and hands over (`apply`).
//! What it read and opened goes on in one value, `FromMaster`: to the
//! orchestrator for `makemigrations`, to `migration up | down | status`,
//! which launch the project's migration crate. `create-superuser` opens its
//! wizard.
mod apply;
mod collect_data;
mod connection;
mod create_superuser;
mod project;
mod treat;
mod validate;

use crate::migration::steps::apply::migrate;
use anyhow::Result;
use runique_i18n::t;

use apply::ApplyConnection;
pub(crate) use apply::FromMaster;
pub use apply::{Command, Paths};
pub(crate) use connection::Connection;
pub(crate) use project::Project;
pub(crate) use treat::with_project_pk;

/// What `.env` says, one key at a time.
type Env<'a> = Box<dyn Fn(&str) -> Option<String> + 'a>;
/// Cargo's description of the project (`cargo metadata`).
type Cargo<'a> = Box<dyn FnOnce() -> Result<String> + 'a>;

pub(crate) struct BuilderMaster<'a> {
    env: Env<'a>,
    cargo: Cargo<'a>,
}

impl<'a> BuilderMaster<'a> {
    /// The project as it is: its environment, and cargo asked for real.
    pub(crate) fn new() -> Self {
        Self {
            env: Box::new(|key: &str| std::env::var(key).ok()),
            cargo: Box::new(collect_data::cargo_metadata),
        }
    }

    /// Another environment than the one of the process.
    #[cfg(test)]
    pub(crate) fn env(mut self, env: impl Fn(&str) -> Option<String> + 'a) -> Self {
        self.env = Box::new(env);
        self
    }

    /// Another description of the project than the one cargo gives.
    #[cfg(test)]
    pub(crate) fn cargo(mut self, cargo: impl FnOnce() -> Result<String> + 'a) -> Self {
        self.cargo = Box::new(cargo);
        self
    }

    /// The steps every command goes through before it starts, one after the
    /// other: the project is read, then checked, then connected to. An
    /// engine in `.env` the project is not compiled for or an unreachable
    /// database stops the command there, before anything is written.
    async fn connected(self) -> Result<ApplyConnection> {
        self.collect_env()?
            .collect_metadata()?
            .treat_features()?
            .treat_primary_key()
            .validate_features()?
            .apply_connection()
            .await
    }

    /// Starts `command` on the project in `paths`.
    pub(crate) async fn execute(self, command: Command, paths: Paths) -> Result<()> {
        // The three that launch the migration crate: what can't run is
        // refused first, before cargo is asked anything.
        match command {
            Command::Up | Command::Down { .. } | Command::Status => {
                migrate::runnable(&paths.migrations)?;
            }
            Command::MakeMigrations { .. } => {}
        }
        self.connected()
            .await?
            .transmit(command, paths)
            .hand_over()
            .await
    }
}

/// `makemigrations` and `migration up | down | status`, as the command line
/// starts them: on the project the command runs in, with its `.env`.
pub async fn execute(command: Command, paths: Paths) -> Result<()> {
    BuilderMaster::of_project().execute(command, paths).await?;
    match command {
        Command::Up => println!("{}", t(runique_i18n::keys::cli::migrate::info::COMPLETE_UP)),
        Command::Down { .. } => println!(
            "{}",
            t(runique_i18n::keys::cli::migrate::info::COMPLETE_DOWN)
        ),
        Command::MakeMigrations { .. } | Command::Status => {}
    }
    Ok(())
}
