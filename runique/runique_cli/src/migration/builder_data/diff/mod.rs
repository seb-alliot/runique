//! The tables dropped, as the comparison finds them. What each case finds is
//! in `data`, by type then by action (`find`); the variants put them
//! together.
pub use crate::migration::data::table::delete::find as dropped_tables;
