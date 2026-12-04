//! Master 3.1: the engine of `.env` must be one the app compiles `runique`
//! with.
mod check;

use anyhow::Result;
use check::check;
use runique_dsl::ast::PkType;

use crate::master::{
    Project,
    treat::{EngineData, TreatPrimaryKey},
};

/// The project, its two engines agreeing.
pub(in crate::master) struct ValidateFeatures {
    pub(in crate::master) project: Project,
    pub(in crate::master) primary_key: PkType,
    pub(in crate::master) engines: EngineData,
}

impl TreatPrimaryKey {
    /// Refuses an engine in `.env` that the project is not compiled for.
    /// Nothing is connected to yet, nothing is written.
    pub(in crate::master) fn validate_features(self) -> Result<ValidateFeatures> {
        check(&self.engines.env, &self.engines.app)?;
        Ok(ValidateFeatures {
            project: Project {
                config: self.config,
            },
            primary_key: self.primary_key,
            engines: self.engines,
        })
    }
}
