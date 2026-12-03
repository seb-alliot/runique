//! Orchestrator 2.1: the order of the changes.
use super::*;

mod from_point;
mod order;

#[cfg(test)]
pub(crate) use order::creation_order;
pub use order::drop_order;
pub(in crate::migration::orchestrator) use order::{Stage, Stages};
