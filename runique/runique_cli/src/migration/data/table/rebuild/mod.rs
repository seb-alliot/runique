//! A table rebuilt under SQLite, which can't change a column in place, nor
//! a key, nor drop a unique column: a new table with the change, filled from
//! the former one, which is dropped, then the new one renamed.
//!
//! The new table is written from the `CREATE TABLE` SQLite keeps of the
//! former one, where only what changes is replaced: it is the
//! one place that holds the `CHECK` constraints, and the only whole
//! definition of a table the project extends.
mod bare;
mod change;
mod definition;
mod execute;
mod holds_in_place;
mod refused;
mod remake;
mod run_kept;
mod stored;
mod uuids;

pub(crate) use change::Change;
pub use execute::execute;
pub(crate) use holds_in_place::holds_in_place;
pub(crate) use remake::remake;

#[cfg(all(test, feature = "sqlite"))]
mod tests;
