//! Orchestrator 4: the batch declared, then written, all or nothing.
mod journal;
mod write_files;

use super::*;
use crate::atomic::AtomicBuilder;
pub(crate) use journal::Journal;
#[cfg(test)]
pub(in crate::migration::orchestrator) use write_files::commit_plan;
pub(crate) use write_files::{MigrateResult, WriteFiles};
