//! What several steps of the migration engine share: the marker lines of
//! the generated files, the columns of a table that exist in the database,
//! the batch of files a command writes, and the launch of the migration crate.
mod crate_dir;
mod journal;
mod launch;
pub mod markers;
pub mod schemas;
mod write_files;

pub(crate) use crate_dir::crate_dir;
pub(crate) use journal::journal;
pub(crate) use launch::launch;
pub use markers::{has_marker, without_marker};
pub use schemas::db_columns;
pub(crate) use write_files::write_files;
