//! Orchestrator 3: the files, once built, handed on to the journal. What
//! can't run with `up` was refused by the organizer, before the build
//! (`builder_order`, its validation).
use super::*;

/// The files of a run, ready to be journalled.
pub(crate) struct Validated {
    pub(crate) migration: Migration,
}

impl Migration {
    /// Hands the files on: the organizer already checked the plan.
    pub(in crate::migration::orchestrator) fn validate(self) -> Validated {
        Validated { migration: self }
    }
}
