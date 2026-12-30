//! `migration down` 4.2: the batch declared, with its journal.
use anyhow::Result;

use super::{prepare::Prepare, report::DownReport};
use crate::{atomic::AtomicBuilder, master::Paths, migration::utils::journal};

/// The batch declared with its journal, and what is told once it is written.
pub(crate) struct Journal {
    pub(super) batch: AtomicBuilder,
    pub(super) report: DownReport,
}

impl Prepare {
    /// Declares the batch and its journal, in the folder of the migrations;
    /// the entity files it changes are beside it. Nothing is written yet.
    pub(super) fn journal(self, paths: &Paths) -> Result<Journal> {
        Ok(Journal {
            batch: journal(&paths.migrations, Some(&paths.entities), self.batch)?,
            report: self.report,
        })
    }
}
