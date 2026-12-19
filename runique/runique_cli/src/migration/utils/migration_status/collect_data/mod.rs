pub(crate) mod applied;

mod has_marker;
mod lib_modules;

use std::fs;

use anyhow::{Context, Result};
pub use has_marker::has_marker;
pub(crate) use lib_modules::lib_modules;
use sea_orm::DatabaseConnection;

use crate::{
    migration::WAIT_MIGRATION, table_runique::migrations_table::FRAMEWORK_MIGRATION_NAMES,
    utils::Refusal,
};

/// The three facts about one migration.
pub(super) struct Facts {
    pub(super) name: String,
    pub(super) in_lib: bool,
    pub(super) in_database: bool,
    pub(super) marked: bool,
}

/// What is read about the migrations, before anything is made of it.
pub(super) struct CollectMigrationStatus {
    pub(super) facts: Vec<Facts>,
}

impl CollectMigrationStatus {
    /// Reads `lib.rs`, `seaql_migrations` and the mark of each file.
    pub(super) async fn collect(db: &DatabaseConnection, migrations_path: &str) -> Result<Self> {
        Self::from_applied(applied::read(db).await?, migrations_path)
    }

    /// [`collect`](Self::collect), once the database said what it `applied`.
    pub(super) fn from_applied(applied: Vec<String>, migrations_path: &str) -> Result<Self> {
        let modules = lib_modules(migrations_path)?;
        let mut facts: Vec<Facts> = modules
            .iter()
            .map(|module| {
                Ok(Facts {
                    name: module.clone(),
                    in_lib: true,
                    in_database: applied.contains(module),
                    marked: has_marker(&module_file(migrations_path, module)?, WAIT_MIGRATION),
                })
            })
            .collect::<Result<_>>()?;
        // The framework's own migrations are in the database without being
        // modules of `lib.rs`: they are no migration of the project.
        facts.extend(
            applied
                .into_iter()
                .filter(|name| {
                    !FRAMEWORK_MIGRATION_NAMES.contains(&name.as_str()) && !modules.contains(name)
                })
                .map(|name| Facts {
                    name,
                    in_lib: false,
                    in_database: true,
                    marked: false,
                }),
        );
        Ok(Self { facts })
    }
}

/// The content of the file of `module`, a module `lib.rs` declares: a
/// refusal about the file when it is missing or can't be read, for its mark
/// would be unknown.
pub(crate) fn module_file(migrations_path: &str, module: &str) -> Result<String> {
    let path = format!("{migrations_path}/{module}.rs");
    fs::read_to_string(&path).with_context(|| {
        Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
            [&path],
        )
        .about_file(&path)
    })
}
