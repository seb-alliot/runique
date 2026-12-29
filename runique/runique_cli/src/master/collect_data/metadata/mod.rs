//! Master 1.2: cargo's description of the project (`cargo metadata`), and
//! the migration crate in it.
mod cargo_metadata;
mod host_triple;
mod migration_package;
mod read_metadata;
mod runique_features_of_manifest;

pub(in crate::master) use cargo_metadata::cargo_metadata;
use host_triple::host_triple;
pub(in crate::master) use read_metadata::{CollectMetadata, MigrationCrate};
