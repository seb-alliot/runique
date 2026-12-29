//! An extension of PostgreSQL, which the queries or the indexes of a table
//! need. Only created: another table, or something else in the database, may
//! use it too, so no migration drops it.
pub(crate) mod create;
