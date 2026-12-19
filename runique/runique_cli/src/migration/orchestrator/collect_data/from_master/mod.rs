//! Orchestrator 1.1: what the master handed over, as the steps read it.
use super::*;
use crate::{db::DatabaseEngine, migration::utils::engine_of_backend};

impl<'a> BuilderOrchestrator<'a> {
    /// The folder of the migration crate's sources.
    pub(in crate::migration::orchestrator) fn migrations_path(&self) -> &'a str {
        &self.from_master.paths.migrations
    }

    /// The folder of the models.
    pub(in crate::migration::orchestrator) fn entities_path(&self) -> &'a str {
        &self.from_master.paths.entities
    }

    /// How that database keeps an enum, as the master decided it.
    pub(in crate::migration::orchestrator) fn enum_storage(&self) -> EnumStorage {
        self.from_master.enum_storage
    }

    /// The engine of the project's database, read on its connection.
    pub(in crate::migration::orchestrator) fn engine(&self) -> Option<DatabaseEngine> {
        engine_of_backend(self.from_master.connection.db.get_database_backend())
    }
}
