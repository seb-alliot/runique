//! The snapshots of a project, all of them.
use super::{
    super::{CollectModels, CollectState, MigrationsFolder},
    read_all_enum_snapshots, read_all_snapshots, read_extend_snapshots,
};
use crate::migration::{utils::migration_status::MigrationFile, *};

/// A snapshot as it is read, and whether it records the lengths of its
/// columns: one written before they were recorded doesn't know them.
pub(crate) struct SnapshotRead {
    pub(crate) schema: ParsedSchema,
    pub(crate) records_lengths: bool,
}

pub(in crate::migration::builder_data::read) struct CollectSnapshots {
    pub(in crate::migration::builder_data::read) declared: CollectModels,
    pub(in crate::migration::builder_data::read) migrations: Vec<MigrationFile>,
    /// The extended framework tables this database doesn't have yet.
    pub(in crate::migration::builder_data::read) tables_to_come: Vec<String>,
    pub(in crate::migration::builder_data::read) folder: MigrationsFolder,
    pub(in crate::migration::builder_data::read) snapshots: Vec<SnapshotRead>,
    pub(in crate::migration::builder_data::read) extension_snapshots: Vec<SnapshotRead>,
    pub(in crate::migration::builder_data::read) enums: Vec<ParsedEnum>,
    /// Why what could not be read wasn't, the models first, in the order of
    /// the reading. Refused by the validation, not here.
    pub(in crate::migration::builder_data::read) unreadable: Vec<anyhow::Error>,
}

impl CollectState {
    /// Reads the snapshots of the tables, of the extended framework tables
    /// and of the enums. A project without the folders has none yet.
    /// Nothing is refused here: what can't be read is noted.
    pub(in crate::migration::builder_data::read) fn collect_snapshots(
        mut self,
        migrations_path: &str,
    ) -> CollectSnapshots {
        let mut unreadable = std::mem::take(&mut self.declared.unreadable);
        let snapshots = read_all_snapshots(migrations_path, &mut unreadable);
        let extension_snapshots = read_extend_snapshots(migrations_path, &mut unreadable);
        let enums = read_all_enum_snapshots(migrations_path, &mut unreadable);
        CollectSnapshots {
            declared: self.declared,
            migrations: self.migrations,
            tables_to_come: self.tables_to_come,
            folder: self.folder,
            snapshots,
            extension_snapshots,
            enums,
            unreadable,
        }
    }
}
