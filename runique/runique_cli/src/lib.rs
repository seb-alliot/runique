//! What the `runique` command does: a new project, the migrations
//! (`makemigrations`, `migration up | down | status`), the superuser, the
//! project's tests. The binary (`main.rs`) only reads the arguments.
// The parts of the framework the commands are written against, under the
// paths they had when they lived in `runique`: the command's own copies, so
// that it builds without the framework. `table_runique` is the copy of the
// framework's tables, one file per table.
pub(crate) mod atomic;
pub mod create_superuser;
pub mod db;
pub(crate) mod master;
pub mod migration;
pub mod new_project;
pub mod table_runique;
pub mod test_runner;
pub mod utils;
pub(crate) mod versions;

pub use master::{Command, Paths, execute};
