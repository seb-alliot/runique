//! Orchestrator 4: the batch declared, then written, all or nothing.
use super::*;

mod journal;
mod write_files;

pub(crate) use write_files::lib_file;
#[cfg(test)]
pub(in crate::migration::orchestrator) use write_files::replace_waiting;
pub(in crate::migration::orchestrator) use write_files::{commit_plan, mark_waiting};
