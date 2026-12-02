//! An index renamed.
mod find;
mod rename_index;
mod write;

pub(crate) use find::find;
pub use rename_index::RenameIndex;
pub(crate) use write::write;
