//! Master 2.2: the type `Pk` stands for in the project, from its features.
mod pk_of;

pub(in crate::master) use pk_of::pk_of;

use super::TreatFeatures;
use crate::db::DatabaseConfig;
use runique_dsl::ast::PkType;

/// The type of `Pk` in the project, beside what gave it.
pub(in crate::master) struct TreatPrimaryKey {
    pub(in crate::master) config: DatabaseConfig,
    pub(in crate::master) features: Vec<String>,
    pub(in crate::master) primary_key: PkType,
}

impl TreatFeatures {
    /// Takes the type from the features already read: cargo is not asked
    /// again.
    pub(in crate::master) fn treat_primary_key(self) -> TreatPrimaryKey {
        TreatPrimaryKey {
            primary_key: pk_of(&self.features),
            config: self.config,
            features: self.features,
        }
    }
}
