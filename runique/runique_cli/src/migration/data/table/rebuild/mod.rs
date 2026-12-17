//! A table rebuilt under SQLite, which can't change a column in place: a new
//! table with the new definition of its columns, filled from the former one,
//! which is dropped, then the new one renamed.
//!
//! The new table is written from the `CREATE TABLE` SQLite keeps of the
//! former one, where only the columns that change are replaced: it is the
//! one place that holds the `CHECK` constraints, and the only whole
//! definition of a table the project extends.
mod bare;
mod definition;
mod execute;
mod refused;
mod run_kept;
mod stored;
mod uuids;

pub use execute::execute;

#[cfg(all(test, feature = "sqlite"))]
mod tests;
