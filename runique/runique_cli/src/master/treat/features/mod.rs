//! Master 2.1: the features of `runique` in the project, read once.
mod features_of;

pub(in crate::master) use features_of::features_of;

use crate::{db::DatabaseConfig, master::collect_data::CollectMetadata};
use anyhow::Result;

/// The features of `runique` that are on in the project.
pub(in crate::master) struct TreatFeatures {
    pub(in crate::master) config: DatabaseConfig,
    pub(in crate::master) features: Vec<String>,
}

impl CollectMetadata {
    /// Reads the features in cargo's description; an error when `runique` is
    /// not in it.
    pub(in crate::master) fn treat_features(self) -> Result<TreatFeatures> {
        Ok(TreatFeatures {
            features: features_of(&self.metadata)?,
            config: self.config,
        })
    }
}
