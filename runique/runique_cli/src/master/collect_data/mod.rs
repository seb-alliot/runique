//! Step 1, what the master reads of the project: the keys of its `.env`,
//! then cargo's description of it.
mod env;
mod metadata;

pub(in crate::master) use env::CollectEnv;
pub(in crate::master) use metadata::{CollectMetadata, cargo_metadata};
