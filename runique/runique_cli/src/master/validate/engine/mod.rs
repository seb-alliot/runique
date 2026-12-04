//! Master 3.3: a migration crate out of the workspace must ask `runique`
//! for the engine of `.env`. Runique writes part of the migrations for the
//! engine of the project: a project already migrated doesn't change engine.
use anyhow::Result;
use runique_dsl::ast::PkType;

use crate::{
    master::{Project, collect_data::MigrationCrate, validate::ValidateMigrationCrate},
    utils::{Refusal, init_migrate::Engine},
};

/// The project, its `.env` and its migration crate on one engine.
pub(in crate::master) struct ValidateEngine {
    pub(in crate::master) project: Project,
    pub(in crate::master) primary_key: PkType,
}

impl ValidateMigrationCrate {
    /// For a migration crate out of the workspace: refuses the reason its
    /// `Cargo.toml` could not be read, then an engine of `.env` it doesn't
    /// give `runique`. A member of the workspace builds with the app, whose
    /// engine 3.1 checked; a crate not read (`create-superuser`) is not
    /// looked at.
    pub(in crate::master) fn validate_engine(self) -> Result<ValidateEngine> {
        if let Some(MigrationCrate::Alone(asked)) = self.engines.migration {
            let asked = asked?;
            let env = &self.engines.env;
            let wanted = Engine::from(env.clone()).feature();
            if !asked.iter().any(|feature| feature == wanted) {
                let asked = match asked.is_empty() {
                    true => "-".to_string(),
                    false => asked.join(", "),
                };
                return Err(Refusal::new(
                    runique_i18n::keys::cli::master::error::ENGINE_CHANGED,
                    [env.name(), wanted, asked.as_str()],
                )
                .into());
            }
        }
        Ok(ValidateEngine {
            project: self.project,
            primary_key: self.primary_key,
        })
    }
}
