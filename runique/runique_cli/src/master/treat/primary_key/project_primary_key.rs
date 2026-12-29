//! The type of `Pk` in the project.
use runique_dsl::ast::PkType;

use super::{
    super::{EngineData, TreatFeatures},
    pk_of,
};
use crate::db::DatabaseConfig;

/// The type of `Pk` in the project, beside what gave it.
pub(in crate::master) struct TreatPrimaryKey {
    pub(in crate::master) config: DatabaseConfig,
    pub(in crate::master) primary_key: PkType,
    pub(in crate::master) engines: EngineData,
}

impl TreatFeatures {
    /// Takes the type from the features already read: cargo is not asked
    /// again.
    pub(in crate::master) fn treat_primary_key(self) -> TreatPrimaryKey {
        TreatPrimaryKey {
            primary_key: pk_of(&self.features),
            config: self.config,
            engines: self.engines,
        }
    }
}
