//! The writes that take a proof: one row, a form, several rows.
#[cfg(feature = "admin")]
pub mod bulk;
pub mod change;
pub mod guarded_write;
pub mod save;
