//! Step 1, what the master reads of the project: the keys of its `.env`,
//! then cargo's description of it and of its migration crate.
mod env;
mod metadata;

pub(in crate::master) use env::CollectEnv;
pub(in crate::master) use metadata::{CollectMetadata, MigrationCrate, cargo_metadata};
