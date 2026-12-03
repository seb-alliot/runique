//! Orchestrator 3: nothing is written unless everything holds.
use super::*;

mod check;

#[cfg(test)]
pub(crate) use check::new_key_to_later_table;
