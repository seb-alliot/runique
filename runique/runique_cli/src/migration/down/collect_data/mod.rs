//! `migration down` 1: what the master hands over, a run cut short taken
//! back, then the migrations to roll back and their status, what their
//! `down` does, and the rows it leaves without a value.
mod from_master;
mod instructions;
mod recover;
mod rows;
mod status;

pub(super) use from_master::from_master;
pub(super) use instructions::{Action, LeftInFiles, TakenBack, Undone, taken_back, undone};
pub(super) use recover::recover;
#[cfg(all(test, feature = "sqlite"))]
pub(super) use rows::tests::{database, steps};
pub(super) use rows::{RowsToFill, hold_text, rows_hold, rows_to_fill};
pub(super) use status::status;
