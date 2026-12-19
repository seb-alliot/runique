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
mod treat;
mod validate;

use std::path::Path;

use anyhow::Result;
use apply::ApplyConnection;
pub use apply::{Command, Paths};
pub(crate) use apply::{Connection, FromMaster, Project, crate_dir, display};
use runique_i18n::t;

use crate::{
    create_superuser::{Prompter, Terminal},
    migration::utils::{DOWN, MAKEMIGRATIONS, UP, treat::destructive::validate::Console},
    utils::lock_project,
};

/// What `.env` says, one key at a time.
type Env<'a> = Box<dyn Fn(&str) -> Option<String> + 'a>;
/// Cargo's description of the project (`cargo metadata`).
type Cargo<'a> = Box<dyn FnOnce() -> Result<String> + 'a>;

pub(crate) struct BuilderMaster<'a> {
    env: Env<'a>,
    cargo: Cargo<'a>,
    /// Who answers the questions of `makemigrations` and `migration down`: no one
    /// unless given, so that nothing waits on a terminal by default.
    console: Console,
    /// Who answers the questions of `create-superuser`.
    prompter: Box<dyn Prompter + Send>,
}

impl<'a> BuilderMaster<'a> {
    /// The project as it is: its environment, and cargo asked for real.
    pub(crate) fn new() -> Self {
        Self {
            env: Box::new(|key: &str| std::env::var(key).ok()),
            cargo: Box::new(collect_data::cargo_metadata),
            console: Console::None,
            prompter: Box::new(Terminal),
        }
    }

    /// Other answers to the questions of `create-superuser` than the
    /// terminal's.
    #[cfg(test)]
    pub(crate) fn prompter(mut self, prompter: impl Prompter + Send + 'static) -> Self {
        self.prompter = Box::new(prompter);
        self
    }

    /// Who answers the questions of `makemigrations` and `migration down`.
    pub(crate) fn console(mut self, console: Console) -> Self {
        self.console = console;
        self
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
    /// engine in `.env` the project is not compiled for, a missing migration
    /// crate or an unreachable database stops the command there, before
    /// anything is written.
    async fn connected(self, command: Command, paths: &Paths) -> Result<ApplyConnection> {
        self.collect_env()?
            .collect_metadata(command, paths)?
            .treat_features()?
            .treat_primary_key()
            .validate_features()?
            .validate_migration_crate(paths)?
            .validate_engine()?
            .apply_connection()
            .await
    }

    /// Starts `command` on the project in `paths`; without `paths`, in the
    /// folders a project has when the command line doesn't say.
    pub(crate) async fn execute(mut self, command: Command, paths: Option<Paths>) -> Result<()> {
        let paths = paths.unwrap_or_default();
        let console = std::mem::replace(&mut self.console, Console::None);
        let prompter = std::mem::replace(&mut self.prompter, Box::new(Terminal));
        self.connected(command, &paths)
            .await?
            .transmit(command, paths, console, prompter)
            .hand_over()
            .await
    }
}

/// `makemigrations`, `migration up | down | status` and `create-superuser`,
/// as the command line starts them: on the project the command runs in,
/// with its `.env`. A `makemigrations`, `migration up` or `migration down`
/// that is refused leaves its reason in its folder of `errors/`
/// (`display::refused`).
pub async fn execute(command: Command, paths: Option<Paths>) -> Result<()> {
    let paths = paths.unwrap_or_default();
    let migrations = paths.migrations.clone();
    let _lock = match command.locked() {
        Some(locked) => lock_project(Path::new(crate_dir(&migrations)), locked)?,
        None => None,
    };
    let done = BuilderMaster::of_project()
        .console(Console::terminal())
        .execute(command, Some(paths))
        .await;
    match command {
        Command::Up => {
            done.map_err(|error| display::refused(error, &migrations, UP))?;
            println!("{}", t(runique_i18n::keys::cli::migrate::info::COMPLETE_UP));
        }
        Command::Down { .. } => {
            done.map_err(|error| display::refused(error, &migrations, DOWN))?;
            println!(
                "{}",
                t(runique_i18n::keys::cli::migrate::info::COMPLETE_DOWN)
            );
        }
        Command::MakeMigrations { .. } => {
            done.map_err(|error| display::refused(error, &migrations, MAKEMIGRATIONS))?;
        }
        Command::Status | Command::CreateSuperuser => done?,
    }
    Ok(())
}

#[cfg(test)]
mod execute_tests {
    use super::*;
    use crate::{atomic::tests::TempDir, utils::child};

    fn command_of(name: &str) -> Command {
        match name {
            "makemigrations" => Command::MakeMigrations { force: false },
            "up" => Command::Up,
            "down" => Command::Down { count: 1 },
            "status" => Command::Status,
            "create-superuser" => Command::CreateSuperuser,
            other => panic!("unknown command {other}"),
        }
    }

    // What the parent reads: the command runs in a folder of its own, which
    // is no project.
    #[test]
    fn child_executes() {
        let Some(name) = child::case() else {
            return;
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        match runtime.block_on(execute(command_of(&name), None)) {
            Ok(()) => println!("RESULT ok"),
            Err(error) => println!("RESULT err: {error:#}"),
        }
    }

    // Outside a project, every command ends on the error that says why, not
    // on a success that did nothing.
    #[test]
    fn a_command_outside_a_project_fails() {
        for name in ["makemigrations", "up", "down", "status", "create-superuser"] {
            let dir = TempDir::new();
            let ran = child::run(
                concat!(module_path!(), "::child_executes"),
                name,
                dir.path(),
                &[],
            );
            assert!(ran.success, "{name}: {}", ran.stderr);
            assert!(
                ran.stdout.contains("RESULT err"),
                "{name}: {}{}",
                ran.stdout,
                ran.stderr
            );
        }
    }
}
