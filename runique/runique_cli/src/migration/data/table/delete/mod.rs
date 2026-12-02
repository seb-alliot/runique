//! A table dropped.
mod delete_table;
mod find;
mod write;

pub use delete_table::DeleteTable;
pub use find::find;
pub(crate) use write::write;
