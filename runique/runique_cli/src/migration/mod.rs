//! The migration engine of the `runique` command. `makemigrations` goes
//! through four steps, each in its folder under `steps`:
//!
//! - `parser`: reads the models (the DSL, through `runique_dsl`) and reads the
//!   snapshots back; both give the description of a table;
//! - `diff`: compares two descriptions and says what changed;
//! - `changes`: checks what changed (destructive elements, names, primary
//!   key) and puts the tables in order;
//! - `generate`: writes the migration files, one function per case.
//!
//! `steps::apply` is what `migration up` does. Around them: the
//! `makemigrations` command, which goes through the steps, and the functions
//! the generated migrations call when they run (`runtime`). The schema of a model, which an
//! application runs with, is `runique::schema`.
pub mod steps;

pub(crate) mod data;
pub(crate) mod data_folder;
pub mod helpers;
pub mod makemigrations;
pub(crate) mod migration_status;
pub mod paths;
pub(crate) mod recover;
pub mod runtime;
pub(crate) mod treat;
pub mod types;

#[cfg(test)]
mod tests;

// Re-exports
pub use helpers::{db_columns, has_marker, without_marker};
pub use paths::*;
pub use sea_query::ForeignKeyAction;
pub use steps::{apply::applied_migrations, changes::*, diff::*, generate::*, parser::*};
pub use types::*;
