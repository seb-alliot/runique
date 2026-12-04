//! Master 2.1: the features of `runique` in the project, read once, and
//! what they say of its engines with the migration crate (`EngineData`).
mod engine_data;
mod engines_of;
mod features_of;

use anyhow::Result;
pub(in crate::master) use engine_data::EngineData;
pub(in crate::master) use engines_of::engines_of;
pub(in crate::master) use features_of::features_of;

use crate::{db::DatabaseConfig, master::collect_data::CollectMetadata};

/// The features of `runique` that are on in the project, and its engines.
pub(in crate::master) struct TreatFeatures {
    pub(in crate::master) config: DatabaseConfig,
    pub(in crate::master) features: Vec<String>,
    pub(in crate::master) engines: EngineData,
}

impl CollectMetadata {
    /// Reads the features in cargo's description; an error when `runique` is
    /// not in it.
    pub(in crate::master) fn treat_features(self) -> Result<TreatFeatures> {
        let features = features_of(&self.metadata)?;
        Ok(TreatFeatures {
            engines: EngineData::of(self.config.engine.clone(), &features, self.migration),
            features,
            config: self.config,
        })
    }
}
