//! A value of an enum: added to its type or renamed in it under PostgreSQL,
//! renamed in the rows where an enum is kept as text. A value taken out is
//! not migrated yet.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod rename;

mod not_in;

use not_in::not_in;
