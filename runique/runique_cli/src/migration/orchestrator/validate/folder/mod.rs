//! Orchestrator 3.1: the batch of the run, worked out on what the read read
//! of the folder of the migrations, never on the disk.
use super::*;
use crate::migration::{
    builder_data::read::collect_data::{EntitiesFolder, MigrationsFolder},
    utils::lib_file::{SEA_ORM_CLI_PLACEHOLDER_MODULE, lib_path},
};

mod planned_entities_mod;
mod planned_lib;

use planned_entities_mod::planned_entities_mod;
use planned_lib::planned_lib;

/// The files of a run and the batch worked out for them.
pub(in crate::migration::orchestrator) struct ValidateFolder {
    pub(in crate::migration::orchestrator) migration: Migration,
    pub(in crate::migration::orchestrator) files: Vec<(PathBuf, SourceItems)>,
}

impl Migration {
    /// Works out the batch of the run on `folder`, the folder of the
    /// migrations as the read found it: the files the build made, in the
    /// order of the plan; the migrations never applied that they replace,
    /// taken away; the `lib.rs` that registers them, when it changes;
    /// the placeholder of `sea-orm-cli migrate init` taken away, whether
    /// `lib.rs` pre-existed or not, since the `lib.rs` of the batch doesn't
    /// name it; the `mod.rs` of `entities`, the entities folder as the read
    /// found it, that declares each of its files, when it changes; and, a run
    /// that comes this far being refused nothing, what a refused run left in
    /// `errors/makemigrations/` taken away.
    pub(in crate::migration::orchestrator) fn validate_folder(
        self,
        folder: &MigrationsFolder,
        migrations_path: &str,
        entities: &EntitiesFolder,
    ) -> ValidateFolder {
        let mut files: Vec<(PathBuf, SourceItems)> = self
            .files
            .files
            .iter()
            .map(|(path, content)| {
                (
                    PathBuf::from(path),
                    SourceItems::Bytes(content.clone().into_bytes()),
                )
            })
            .collect();
        let replaced = match &self.waiting {
            Waiting::Replaced(modules) => modules.as_slice(),
            Waiting::None | Waiting::Unchanged(_) => &[],
        };
        // One written again under its own name is replaced by its new file.
        files.extend(
            replaced
                .iter()
                .filter(|module| !self.files.lib_modules.contains(module))
                .map(|module| {
                    (
                        PathBuf::from(module_file_path(migrations_path, module)),
                        SourceItems::Remove,
                    )
                }),
        );
        if let Some(lib) = planned_lib(folder.lib.as_deref(), &self.files.lib_modules, replaced) {
            files.push((
                PathBuf::from(lib_path(migrations_path)),
                SourceItems::Bytes(lib.into_bytes()),
            ));
        }
        if let Some(declarations) = planned_entities_mod(entities) {
            files.push((
                entities.mod_file(),
                SourceItems::Bytes(declarations.into_bytes()),
            ));
        }
        if folder.placeholder {
            files.push((
                PathBuf::from(module_file_path(
                    migrations_path,
                    SEA_ORM_CLI_PLACEHOLDER_MODULE,
                )),
                SourceItems::Remove,
            ));
        }
        files.extend(
            folder
                .errors
                .iter()
                .map(|path| (path.clone(), SourceItems::Remove)),
        );
        ValidateFolder {
            migration: self,
            files,
        }
    }
}
