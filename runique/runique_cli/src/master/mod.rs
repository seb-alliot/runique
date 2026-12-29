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
mod run_command;
mod treat;
mod validate;

pub use apply::{Command, Paths};
pub(crate) use apply::{Connection, FromMaster, Project, crate_dir, display};
pub(crate) use run_command::BuilderMaster;
use run_command::Cargo;
pub use run_command::execute;
