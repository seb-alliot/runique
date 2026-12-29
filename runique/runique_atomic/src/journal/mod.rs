//! The batch's journal: what has to be on disk for a power cut to be repaired.
//! Written before the first file is touched, removed last. Found at the next
//! start, it tells which files to put back, or, when every file was already in
//! place, that only the cleanup is left to finish.
mod examine_files;
mod journal_file;
mod repair_batch;
#[cfg(test)]
pub(crate) use examine_files::examine;
#[cfg(any(test, feature = "test-support"))]
pub(crate) use journal_file::JournalFile;
#[cfg(test)]
pub(crate) use journal_file::read;
pub(crate) use journal_file::{Journal, NAME, mark_placed, remove, write};
pub use repair_batch::{interrupted, recover_from, recover_from_both};
