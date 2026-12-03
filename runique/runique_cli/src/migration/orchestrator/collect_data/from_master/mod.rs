//! Orchestrator 1.1: what the master handed over, as the steps read it.
use super::*;

impl<'a> BuilderOrchestrator<'a> {
    /// The folder of the migration crate's sources.
    pub(in crate::migration::orchestrator) fn migrations_path(&self) -> &'a str {
        &self.from_master.paths.migrations
    }

    /// The folder of the models.
    pub(in crate::migration::orchestrator) fn entities_path(&self) -> &'a str {
        &self.from_master.paths.entities
    }

    /// The engine the project's database runs on.
    pub(in crate::migration::orchestrator) fn engine(&self) -> DatabaseEngine {
        self.from_master.project.config.engine.clone()
    }

    /// How that database keeps an enum, as the master decided it.
    pub(in crate::migration::orchestrator) fn enum_storage(&self) -> EnumStorage {
        self.from_master.enum_storage
    }
}
