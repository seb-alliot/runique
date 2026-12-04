//! `migration up` 4.2: the batch declared, with its journal.
use anyhow::Result;

use super::{prepare::Prepare, record_applied::Recorded};
use crate::{atomic::AtomicBuilder, migration::utils::journal};

/// The batch declared with its journal, and what it records.
pub(crate) struct Journal {
    pub(crate) batch: AtomicBuilder,
    pub(crate) recorded: Recorded,
}

impl Prepare {
    /// Declares the batch and its journal, in the folder of the migrations;
    /// the entity files it changes are beside it. Nothing is written yet.
    pub(crate) fn journal(self, migrations_path: &str, entities_path: &str) -> Result<Journal> {
        Ok(Journal {
            batch: journal(migrations_path, Some(entities_path), self.batch)?,
            recorded: self.recorded,
        })
    }
}
