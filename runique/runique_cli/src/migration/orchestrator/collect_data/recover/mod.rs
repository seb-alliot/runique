//! Orchestrator 1.2: a run the power cut short is taken back first.
use super::*;

/// The project made whole again: the steps start from it.
pub(crate) struct Recover {
    /// True when a run the power cut short was taken back: the master says
    /// it once the command is done.
    pub(crate) repaired: bool,
}

impl BuilderOrchestrator<'_> {
    /// Takes back a cut run, before `lib.rs` is read: it may have been left
    /// half written.
    pub(in crate::migration::orchestrator) fn recover(&self) -> Result<Recover> {
        Ok(Recover {
            repaired: repair_interrupted_run_with_entities(
                std::path::Path::new(self.migrations_path()),
                std::path::Path::new(self.entities_path()),
            )?,
        })
    }
}
