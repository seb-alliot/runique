//! Orchestrator 3.2: no file is written over, but a migration never applied.
use std::path::Path;

use super::*;
use crate::{
    migration::{builder_data::read::collect_data::MigrationsFolder, utils::same_name},
    utils::Refusal,
};

impl ValidateFolder {
    /// Refuses a file of a migration of the run that `folder` already
    /// holds, whatever the case of its name: the batch would replace it
    /// without a word. A migration never applied that the run replaces may
    /// carry the same name, when both runs fall in the same second; any other
    /// file stops the run here, before anything is written.
    pub(in crate::migration::orchestrator) fn validate_existing(
        self,
        folder: &MigrationsFolder,
        migrations_path: &str,
    ) -> Result<Validated> {
        for module in &self.migration.files.lib_modules {
            if matches!(&self.migration.waiting, Waiting::Replaced(replaced) if replaced.contains(module))
            {
                continue;
            }
            let file = module_file_path(migrations_path, module);
            if folder
                .files
                .iter()
                .any(|name| same_name(Path::new(&file), name))
            {
                return Err(Refusal::new(
                    runique_i18n::keys::cli::makemigrations::error::FILE_EXISTS,
                    [&file],
                )
                .about_file(&file)
                .into());
            }
        }
        Ok(Validated {
            migration: self.migration,
            files: self.files,
        })
    }
}
