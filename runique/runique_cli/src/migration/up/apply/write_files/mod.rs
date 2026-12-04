//! `migration up` 4.3: the batch written, all of it or nothing.
use anyhow::Result;

use super::{journal::Journal, record_applied::Recorded};
use crate::migration::utils::write_files;

/// The batch written, and what it records.
pub(crate) struct WriteFiles {
    pub(crate) recorded: Recorded,
}

impl Journal {
    /// Writes the batch: all of it, or the project as it was.
    pub(crate) fn write(self) -> Result<WriteFiles> {
        write_files(self.batch)?;
        Ok(WriteFiles {
            recorded: self.recorded,
        })
    }
}
