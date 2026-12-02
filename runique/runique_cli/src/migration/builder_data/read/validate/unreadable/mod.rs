//! Read 3.1: what can't be read, and the models that can't stand together.
pub(crate) mod enums_of;

mod files;
mod located;
mod models;

pub(crate) use files::validate_files;
pub(crate) use located::located;
pub(crate) use models::validate_models;

use crate::migration::builder_data::read::{ReadState, treat::TreatRead};
use anyhow::Result;

pub(in crate::migration::builder_data::read) struct ValidateUnreadable {
    pub(in crate::migration::builder_data::read) state: ReadState,
}

impl TreatRead {
    /// Refuses what the reading could not read, by the first reason it
    /// noted, then an enum declared twice, a `belongs_to` whose target is no
    /// model, and two models of one table.
    pub(in crate::migration::builder_data::read) fn validate_unreadable(
        self,
        entities_path: &str,
    ) -> Result<ValidateUnreadable> {
        validate_files(self.unreadable)?;
        validate_models(
            &self.state.models,
            &self.state.paused,
            &self.checks,
            entities_path,
        )?;
        Ok(ValidateUnreadable { state: self.state })
    }
}
