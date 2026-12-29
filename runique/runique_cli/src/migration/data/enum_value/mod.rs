//! A value of an enum: added to its type or renamed in it under PostgreSQL,
//! renamed in the rows where an enum is kept as text; merged into another,
//! or taken out by `down`, on every engine.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod remove;
pub(crate) mod rename;

mod not_in;
mod partial_indexes;
mod place_list;
mod replace_type;

use not_in::not_in;
use place_list::place_list;
