//! What is read off the disk, by its former names: the entities of the
//! project, its Rust files, its snapshots (`data_folder::read`).
pub use crate::migration::data_folder::read::scan;
pub(crate) use crate::migration::data_folder::read::{rust_files, snapshot};
