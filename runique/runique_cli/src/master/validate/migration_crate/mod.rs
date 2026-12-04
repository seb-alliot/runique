//! Master 3.2: the migration crate must exist.
use anyhow::Result;
use runique_dsl::ast::PkType;

use crate::{
    master::{
        Paths, Project, collect_data::MigrationCrate, crate_dir, treat::EngineData,
        validate::ValidateFeatures,
    },
    utils::Refusal,
};

/// The project, its migration crate there.
pub(in crate::master) struct ValidateMigrationCrate {
    pub(in crate::master) project: Project,
    pub(in crate::master) primary_key: PkType,
    pub(in crate::master) engines: EngineData,
}

impl ValidateFeatures {
    /// Refuses a command on the migrations of a project that has no
    /// migration crate, as the reading noted it: `runique new` writes it, no
    /// command does any more.
    pub(in crate::master) fn validate_migration_crate(
        self,
        paths: &Paths,
    ) -> Result<ValidateMigrationCrate> {
        if let Some(MigrationCrate::Missing) = self.engines.migration {
            return Err(Refusal::new(
                runique_i18n::keys::cli::master::error::CRATE_MISSING,
                [crate_dir(&paths.migrations)],
            )
            .into());
        }
        Ok(ValidateMigrationCrate {
            project: self.project,
            primary_key: self.primary_key,
            engines: self.engines,
        })
    }
}
