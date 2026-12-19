//! BuilderOrder 1: what the organizer works on.
use chrono::DateTime;

use super::*;

/// What the data builder answered, the state it answered on, how
/// the database keeps an enum, the migrations of the project and the time of the run.
pub(in crate::migration::orchestrator) struct CollectOrder {
    pub(in crate::migration::orchestrator) diff: Diff,
    pub(in crate::migration::orchestrator) state: ReadState,
    /// How the database keeps an enum.
    pub(in crate::migration::orchestrator) storage: EnumStorage,
    /// The migrations of the project: what each file of the run may start
    /// from, and the seconds already taken.
    pub(in crate::migration::orchestrator) starting_points: Vec<String>,
    /// Read once: a plan worked out again after a question keeps the names
    /// of its files.
    pub(in crate::migration::orchestrator) now: DateTime<Utc>,
}

impl BuilderOrder<'_> {
    /// Takes the answers, beside the state the read handed back, the
    /// migrations of the project and the time.
    pub(in crate::migration::orchestrator) fn collect(&self, diff: Diff) -> CollectOrder {
        CollectOrder {
            diff,
            state: self.transmit.state.clone(),
            storage: self.orchestrator.enum_storage(),
            starting_points: self.transmit.starting_points(),
            now: Utc::now(),
        }
    }
}
