//! BuilderOrder 1: what the organizer works on.
use super::*;

/// What the data builder answered, and the state it answered on.
pub(in crate::migration::orchestrator) struct CollectOrder {
    pub(in crate::migration::orchestrator) diff: Diff,
    pub(in crate::migration::orchestrator) state: ReadState,
}

impl BuilderOrder<'_> {
    /// Takes the answers, beside the state the read handed back.
    pub(in crate::migration::orchestrator) fn collect(&self, diff: Diff) -> CollectOrder {
        CollectOrder {
            diff,
            state: self.transmit.state.clone(),
        }
    }
}
