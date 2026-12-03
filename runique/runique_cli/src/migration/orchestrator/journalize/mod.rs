//! Orchestrator 4: the batch declared, then written, all or nothing.
use super::*;

mod journal;
mod write_files;

pub(crate) use journal::Journal;
#[cfg(test)]
use journal::journal_plan;
#[cfg(test)]
pub(in crate::migration::orchestrator) use write_files::commit_plan;
use write_files::planned_lib;
pub(crate) use write_files::{MigrateResult, WriteFiles};
