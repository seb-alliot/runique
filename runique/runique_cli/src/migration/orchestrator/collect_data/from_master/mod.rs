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

    /// Whether that database changes the keys of an existing table in
    /// place: under SQLite, the variants refuse a key added or removed.
    pub(in crate::migration::orchestrator) fn key_support(&self) -> KeySupport {
        KeySupport::of_engine(&self.from_master.project.config.engine)
    }

    /// How that database keeps an enum, as the master decided it.
    pub(in crate::migration::orchestrator) fn enum_storage(&self) -> EnumStorage {
        self.from_master.enum_storage
    }
}
