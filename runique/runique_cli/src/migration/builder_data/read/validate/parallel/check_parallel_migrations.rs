//! Two migrations starting from the same point are refused.
use anyhow::Result;

use super::{super::ValidateUnreadable, check_parallel};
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
