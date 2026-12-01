//! Master 2.2: the type `Pk` stands for in the project, from its features.
mod alias_used;
mod has_word;
mod pk_of;
mod with_project_pk;

use alias_used::alias_used;
use has_word::has_word;
pub(in crate::master) use pk_of::pk_of;
pub(crate) use with_project_pk::with_project_pk;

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
