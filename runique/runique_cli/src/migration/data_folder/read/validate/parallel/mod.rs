//! Read 3.2: two migrations written in parallel for the same thing.
mod check_parallel;
mod started_from;

pub use check_parallel::check_parallel;
pub use started_from::started_from;

use super::ValidateUnreadable;
use crate::migration::data_folder::read::ReadState;
use anyhow::Result;

pub(in crate::migration::data_folder::read) struct ValidateParallel {
    pub(in crate::migration::data_folder::read) state: ReadState,
}

impl ValidateUnreadable {
    /// Refuses two migrations that start from the same one for the same
    /// table.
    pub(in crate::migration::data_folder::read) fn validate_parallel(
        self,
        migrations_path: &str,
    ) -> Result<ValidateParallel> {
        check_parallel(migrations_path)?;
        Ok(ValidateParallel { state: self.state })
    }
}
