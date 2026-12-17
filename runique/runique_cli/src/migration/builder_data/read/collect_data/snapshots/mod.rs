//! Read 1.5: what the project has migrated, one function per file: the
//! snapshots of the tables, of the extended framework tables and of the
//! enums, and what is read of one of them.
mod enum_snapshot_dir;
mod enum_snapshot_file_path;
mod extend_snapshot_dir;
mod extend_snapshot_file_path;
mod extended_tables;
mod former_snapshot_dir;
mod parse_create_file;
mod read_all;
mod read_all_enum_snapshots;
mod read_all_snapshots;
mod read_enum_snapshots;
mod read_extend;
mod read_extend_snapshots;
mod read_snapshot;
mod records_lengths;
mod snapshot_dir;
mod snapshot_file_path;
mod table_snapshot_on_disk;

use std::{fs, path::Path};

use anyhow::{Context, Result};
pub(crate) use extended_tables::extended_tables;
pub use parse_create_file::parse_create_file;
pub(crate) use read_all::read_all;
pub(crate) use read_all_enum_snapshots::read_all_enum_snapshots;
pub(crate) use read_all_snapshots::read_all_snapshots;
pub use read_enum_snapshots::read_enum_snapshots;
pub(crate) use read_extend::read_extend;
pub(crate) use read_extend_snapshots::read_extend_snapshots;
pub(crate) use read_snapshot::read_snapshot;
pub(crate) use records_lengths::records_lengths;

use super::{CollectModels, CollectState, MigrationsFolder};
use crate::migration::{
    builder_data::read::collect_data::models::{
        read_rust_files::read_rust_files, rust_files::rust_files,
    },
    utils::{migration_status::MigrationFile, read_or_refuse},
    *,
};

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
pub use enum_snapshot_dir::enum_snapshot_dir;
pub use enum_snapshot_file_path::enum_snapshot_file_path;
pub use extend_snapshot_dir::extend_snapshot_dir;
pub use extend_snapshot_file_path::extend_snapshot_file_path;
pub use former_snapshot_dir::former_snapshot_dir;
pub use snapshot_dir::snapshot_dir;
pub use snapshot_file_path::snapshot_file_path;
pub use table_snapshot_on_disk::table_snapshot_on_disk;
