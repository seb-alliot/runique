//! The files `migration up` writes once it succeeded.
use std::path::PathBuf;

use super::super::record_applied::Recorded;
use crate::atomic::SourceItems;

/// `migration up` 4.1: the files of the batch, in memory (path and what to
/// do with it), and what the batch records.
pub(crate) struct Prepare {
    pub(crate) batch: Vec<(PathBuf, SourceItems)>,
    pub(crate) recorded: Recorded,
}
