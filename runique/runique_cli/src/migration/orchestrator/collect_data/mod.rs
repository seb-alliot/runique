//! Orchestrator 1: what it takes from the master, hands to the data
//! builder, takes back, and the way it then goes.
use super::*;

mod answers;

pub use answers::Diff;
#[cfg(test)]
pub(crate) use answers::table_changes;

mod from_master;
mod recover;
mod route;
mod transmit;
