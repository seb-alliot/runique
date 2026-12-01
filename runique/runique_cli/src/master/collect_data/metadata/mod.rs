//! Master 1.2: cargo's description of the project (`cargo metadata`).
mod cargo_metadata;
mod host_triple;

pub(in crate::master) use cargo_metadata::cargo_metadata;
use host_triple::host_triple;

use super::CollectEnv;
use crate::db::DatabaseConfig;
use anyhow::Result;

/// Cargo's description of the project, beside what `.env` named.
pub(in crate::master) struct CollectMetadata {
    pub(in crate::master) config: DatabaseConfig,
    pub(in crate::master) metadata: String,
}

impl CollectEnv<'_> {
    /// Asks cargo, once for every step that follows.
    pub(in crate::master) fn collect_metadata(self) -> Result<CollectMetadata> {
        Ok(CollectMetadata {
            config: self.config,
            metadata: (self.cargo)()?,
        })
    }
}
