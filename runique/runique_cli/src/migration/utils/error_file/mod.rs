//! The folder of the errors, `errors/` beside `snapshots/`: one folder per
//! command, one file per table, enum or file a refusal is about. It tells
//! the last run only, and no command reads it.
mod error_files;
mod errors_dir;
mod file_name;
mod previous_files;
mod same_name;

pub(crate) use error_files::error_files;
pub(crate) use errors_dir::{DOWN, MAKEMIGRATIONS, UP, errors_dir};
use file_name::file_name;
pub(crate) use previous_files::previous_files;
pub(crate) use same_name::same_name;
