//! Orchestrator 3: the batch of the run, worked out on the folder of the
//! migrations as the read found it (`folder`), then a file of a migration
//! the folder already holds refused (`existing`). What can't run with `up`
//! was refused by the organizer, before the build (`builder_order`, its
//! validation).
use super::*;

mod existing;
mod folder;

use folder::ValidateFolder;

/// The files of a run and the whole batch that writes them, ready to be
/// journalled.
pub(crate) struct Validated {
    pub(crate) migration: Migration,
    /// The files the build made, `lib.rs`, the placeholder and the errors
    /// taken away: everything the batch writes or removes.
    pub(crate) files: Vec<(PathBuf, SourceItems)>,
}
