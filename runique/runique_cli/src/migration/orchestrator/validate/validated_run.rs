//! A run that may be written.
use super::super::*;

/// The files of a run and the whole batch that writes them, ready to be
/// journalled.
pub(crate) struct Validated {
    pub(crate) migration: Migration,
    /// The files the build made, `lib.rs`, the placeholder and the errors
    /// taken away: everything the batch writes or removes.
    pub(crate) files: Vec<(PathBuf, SourceItems)>,
}
