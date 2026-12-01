//! What several commands call: the two branches of a migration and the
//! destructive elements (`treat`), the status of the migrations, the
//! recovery of a cut run, the batch of files a command writes, the launch
//! of the migration crate, what a migration module is about by its name,
//! the marks a generated migration carries and the `lib.rs` of a new
//! migration crate.
mod error_file;
mod journal;
mod launch;
pub(crate) mod lib_file;
pub mod markers;
pub(crate) mod migration_status;
pub mod module_target;
pub(crate) mod recover;
pub(crate) mod treat;
mod write_files;

pub(crate) use journal::journal;
pub(crate) use launch::launch_crate;
pub(crate) use write_files::write_files;
