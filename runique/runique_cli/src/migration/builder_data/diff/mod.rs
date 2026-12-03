//! What the comparison still hands as a `Changes`, for the guard of the
//! destructive changes and the snapshots to upgrade: the table created from
//! nothing. What each case finds is in `data`, by type then by action
//! (`find`); the variants put them together.
mod creation_of;

pub use crate::migration::data::table::delete::find as dropped_tables;
pub use creation_of::creation_of;
