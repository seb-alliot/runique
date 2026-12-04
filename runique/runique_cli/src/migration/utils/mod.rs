//! What several commands call: the two branches of a migration and the
//! destructive elements (`treat`), the status of the migrations, the
//! recovery of a cut run, the batch of files a command writes, the launch
//! of the migration crate, what a migration module is about by its name,
//! the marks a generated migration carries, the `lib.rs` of a new
//! migration crate, what a snapshot holds once the renames of a run are
//! followed, the snapshot of a thing under its name or its former one, and
//! the folder of the errors (`error_file`).
mod brought_in_line;
mod cycle_keys;
mod enum_name_of;
mod error_file;
mod journal;
mod launch;
pub(crate) mod lib_file;
pub mod markers;
mod max_name_length;
pub(crate) mod migration_status;
pub mod module_target;
pub(crate) mod recover;
mod refuse_key_change;
mod refuse_long_names;
mod snapshot_of;
pub(crate) mod treat;
mod write_files;

pub(crate) use brought_in_line::brought_in_line;
pub(crate) use cycle_keys::cycle_keys;
pub(crate) use enum_name_of::enum_name_of;
pub(crate) use error_file::{MAKEMIGRATIONS, error_files, errors_dir};
pub(crate) use journal::journal;
pub(crate) use launch::launch_crate;
pub(crate) use max_name_length::MAX_NAME_LENGTH;
pub(crate) use refuse_key_change::refuse_key_change;
pub(crate) use refuse_long_names::refuse_long_names;
pub(crate) use snapshot_of::snapshot_of;
pub(crate) use write_files::write_files;
