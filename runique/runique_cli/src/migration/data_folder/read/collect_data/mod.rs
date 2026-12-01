//! Read 1: what is read, each source in its folder.
mod models;
mod snapshots;
mod status;

pub(crate) use models::{ModelFile, read_models, rust_files};
pub use models::{extend, scan};
pub use snapshots::read_enum_snapshots;
pub(crate) use snapshots::snapshot;

pub(in crate::migration::data_folder::read) use models::CollectModels;
pub(in crate::migration::data_folder::read) use snapshots::CollectSnapshots;
pub(in crate::migration::data_folder::read) use status::CollectStatus;
