//! `migration down` 4.3: the batch written, all of it or nothing.
use anyhow::Result;

use super::{journal::Journal, report::DownReport};
use crate::migration::utils::write_files;

impl Journal {
    /// Writes the batch: all of it, or the project as it was.
    pub(super) fn write(self) -> Result<DownReport> {
        write_files(self.batch)?;
        Ok(self.report)
    }
}
