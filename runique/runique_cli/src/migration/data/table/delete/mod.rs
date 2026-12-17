//! A table dropped.
mod delete_table;
mod find;
mod write;

pub use delete_table::DeleteTable;
pub(crate) use find::FRAMEWORK_TABLE_PREFIX;
pub use find::find;
pub(crate) use write::write;
