//! The master of the commands that work on a project's database: what has
//! to hold before any of them starts, read once and the same way for all.
//! It reads the project (`.env`, the features of `runique` in `Cargo.toml`),
//! refuses two engines that differ, and connects: one entry point for every
//! command. What it read and opened goes on in one value, `FromMaster`:
//! to the orchestrator for `makemigrations`, to `migration up | down |
//! status`, which launch the project's migration crate. `create-superuser`
//! opens its wizard.
mod connection;
mod create_superuser;
mod project;
mod transmit;

use crate::{
    db::DatabaseConfig,
    migration::{
        EnumStorage,
        makemigrations::run,
        steps::{
            apply::migrate,
            parser::files::{project_engine, project_pk},
        },
    },
};
use anyhow::Result;
use runique_dsl::ast::PkType;
use runique_i18n::{t, tf};

pub(crate) use connection::Connection;
pub(crate) use project::Project;
use project::read_project;
pub(crate) use transmit::FromMaster;
pub use transmit::{Command, Paths};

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
            cargo: Box::new(project_pk::cargo_metadata),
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
}

/// `makemigrations` and `migration up | down | status`, as the command line
/// starts them: on the project the command runs in, with its `.env`.
pub async fn execute(command: Command, paths: Paths) -> Result<()> {
    dotenvy::dotenv().ok();
    BuilderMaster::new().execute(command, paths).await?;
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
