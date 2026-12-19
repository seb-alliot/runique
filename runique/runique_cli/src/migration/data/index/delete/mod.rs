//! An index dropped: from its table, in a snapshot.
mod delete_index;
mod execute;
mod find;
mod snapshot_index;
mod write;

pub use delete_index::DeleteIndex;
pub use execute::execute;
pub(crate) use find::find;
pub(crate) use snapshot_index::snapshot_index;
pub(crate) use write::write;
