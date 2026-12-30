//! An index renamed.
mod execute;
mod find;
mod rename_index;
mod write;

pub use execute::execute;
pub(crate) use find::find;
pub use rename_index::RenameIndex;
pub(crate) use write::write;
