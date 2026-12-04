//! Read 3.2: two migrations written in parallel for the same thing.
mod check_parallel;
mod started_from;

use anyhow::Result;
pub use check_parallel::check_parallel;
pub use started_from::started_from;

use super::ValidateUnreadable;
use crate::migration::builder_data::read::ReadState;

pub(in crate::migration::builder_data::read) struct ValidateParallel {
    pub(in crate::migration::builder_data::read) state: ReadState,
}

impl ValidateUnreadable {
    /// Refuses two migrations that start from the same one for the same
    /// table.
    pub(in crate::migration::builder_data::read) fn validate_parallel(
        self,
        migrations_path: &str,
    ) -> Result<ValidateParallel> {
        check_parallel(migrations_path)?;
        Ok(ValidateParallel { state: self.state })
    }
}
