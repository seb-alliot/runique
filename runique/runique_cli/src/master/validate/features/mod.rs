//! Master 3.1: the engine of `.env` must be in the features of the project.
mod check;

use check::check;

use crate::master::{Project, treat::TreatPrimaryKey};
use anyhow::Result;
use runique_dsl::ast::PkType;

/// The project, its two engines agreeing.
pub(in crate::master) struct ValidateFeatures {
    pub(in crate::master) project: Project,
    pub(in crate::master) primary_key: PkType,
}

impl TreatPrimaryKey {
    /// Refuses an engine in `.env` that the project is not compiled for.
    /// Nothing is connected to yet, nothing is written.
    pub(in crate::master) fn validate_features(self) -> Result<ValidateFeatures> {
        check(&self.config.engine, &self.features)?;
        Ok(ValidateFeatures {
            project: Project {
                config: self.config,
            },
            primary_key: self.primary_key,
        })
    }
}
