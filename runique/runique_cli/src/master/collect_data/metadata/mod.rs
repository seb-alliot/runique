//! Master 1.2: cargo's description of the project (`cargo metadata`), and
//! the migration crate in it.
mod cargo_metadata;
mod host_triple;
mod migration_package;
mod runique_features_of_manifest;

use std::path::Path;

use anyhow::Result;
pub(in crate::master) use cargo_metadata::cargo_metadata;
use host_triple::host_triple;
use migration_package::migration_package;
use runique_features_of_manifest::runique_features_of_manifest;

use super::CollectEnv;
use crate::{
    db::DatabaseConfig,
    master::{Command, Paths, crate_dir},
    utils::Refusal,
};

/// The migration crate, as the master read it. Nothing is refused here: the
/// validation does (3.2, 3.3).
pub(in crate::master) enum MigrationCrate {
    /// No `Cargo.toml` where the paths say.
    Missing,
    /// A member of the workspace: it builds with the app, whose features
    /// cargo gives it.
    WithApp,
    /// Out of the workspace (a project without the workspace `runique new`
    /// writes): it builds alone, with the features its own `Cargo.toml`
    /// gives `runique`, or the reason that file can't be read.
    Alone(Result<Vec<String>>),
}

/// Cargo's description of the project, beside what `.env` named, and its
/// migration crate; `None` for a command that doesn't work on the
/// migrations (`create-superuser`).
pub(in crate::master) struct CollectMetadata {
    pub(in crate::master) config: DatabaseConfig,
    pub(in crate::master) metadata: serde_json::Value,
    pub(in crate::master) migration: Option<MigrationCrate>,
}

impl CollectEnv<'_> {
    /// Asks cargo, once for every step that follows, and reads its answer
    /// once: an answer that is not JSON stops the command. For a command on the
    /// migrations, looks at the migration crate too: a member of the
    /// workspace is in cargo's answer; for one out of it, its `Cargo.toml`
    /// is read, and cargo is not asked again.
    pub(in crate::master) fn collect_metadata(
        self,
        command: Command,
        paths: &Paths,
    ) -> Result<CollectMetadata> {
        let metadata: serde_json::Value = serde_json::from_str(&(self.cargo)()?).map_err(|e| {
            anyhow::Error::new(Refusal::new(
                runique_i18n::keys::cli::master::error::PROJECT_PK_CARGO,
                [e.to_string()],
            ))
        })?;
        let migration = match command {
            Command::CreateSuperuser => None,
            Command::MakeMigrations { .. }
            | Command::Up
            | Command::Down { .. }
            | Command::Status => Some(migration_crate(&metadata, paths)),
        };
        Ok(CollectMetadata {
            config: self.config,
            metadata,
            migration,
        })
    }
}

/// The migration crate of `paths`, by cargo's description of the project.
fn migration_crate(metadata: &serde_json::Value, paths: &Paths) -> MigrationCrate {
    let manifest = Path::new(crate_dir(&paths.migrations)).join("Cargo.toml");
    if !manifest.is_file() {
        return MigrationCrate::Missing;
    }
    match migration_package(metadata).is_some() {
        true => MigrationCrate::WithApp,
        false => MigrationCrate::Alone(runique_features_of_manifest(&manifest)),
    }
}
