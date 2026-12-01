//! Read 1: what is read, each source in its folder.
mod database;
pub(crate) mod models;
pub(crate) mod snapshots;
mod state;
mod status;

pub(crate) use models::{MacroCollector, ModelFile};

pub(in crate::migration::builder_data::read) use models::CollectModels;
pub(in crate::migration::builder_data::read) use snapshots::CollectSnapshots;
pub(in crate::migration::builder_data::read) use status::CollectStatus;
