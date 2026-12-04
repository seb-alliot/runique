//! Orchestrator 4: the batch declared, then written, all or nothing.
use super::*;
use crate::atomic::AtomicBuilder;

mod journal;
mod write_files;

pub(crate) use journal::Journal;
#[cfg(test)]
pub(in crate::migration::orchestrator) use write_files::commit_plan;
pub(crate) use write_files::{MigrateResult, WriteFiles};
