//! Read 1.5: what the project has migrated.
pub(crate) mod snapshot;

mod read_enum_snapshots;

pub use read_enum_snapshots::read_enum_snapshots;

use super::{CollectModels, CollectStatus};
use crate::migration::{
    migration_status::MigrationFile,
    types::{ParsedEnum, ParsedSchema},
};
use anyhow::Result;

pub(in crate::migration::data_folder::read) struct CollectSnapshots {
    pub(in crate::migration::data_folder::read) declared: CollectModels,
    pub(in crate::migration::data_folder::read) migrations: Vec<MigrationFile>,
    pub(in crate::migration::data_folder::read) snapshots: Vec<ParsedSchema>,
    pub(in crate::migration::data_folder::read) extension_snapshots: Vec<ParsedSchema>,
    pub(in crate::migration::data_folder::read) enums: Vec<ParsedEnum>,
}

impl CollectStatus {
    /// Reads the snapshots of the tables, of the extended framework tables
    /// and of the enums. A project without the folders has none yet.
    pub(in crate::migration::data_folder::read) fn collect_snapshots(
        self,
        migrations_path: &str,
    ) -> Result<CollectSnapshots> {
        Ok(CollectSnapshots {
            snapshots: snapshot::read_all(migrations_path)?,
            extension_snapshots: snapshot::read_extend(migrations_path)?,
            enums: read_enum_snapshots(migrations_path)?,
            declared: self.declared,
            migrations: self.migrations,
        })
    }
}
