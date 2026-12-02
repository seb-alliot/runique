//! An index dropped.
mod delete_index;
mod find;
mod write;

pub use delete_index::DeleteIndex;
pub(crate) use find::find;
pub(crate) use write::write;
