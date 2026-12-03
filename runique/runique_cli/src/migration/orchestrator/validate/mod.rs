//! Orchestrator 3: nothing is written unless everything holds.
use super::*;

mod check;

pub(crate) use check::Validated;

#[cfg(test)]
pub(crate) use check::new_key_to_later_table;
