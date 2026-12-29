//! Read 1.5: what the project has migrated, one function per file: the
//! snapshots of the tables, of the extended framework tables and of the
//! enums, and what is read of one of them.
mod collect_snapshots;
mod read_snapshots;
mod snapshot_paths;
pub(in crate::migration::builder_data::read) use collect_snapshots::CollectSnapshots;
pub(crate) use collect_snapshots::SnapshotRead;

use std::{fs, path::Path};

use anyhow::{Context, Result};

use crate::migration::{
    builder_data::read::collect_data::models::{
        read_rust_files::read_rust_files, rust_files::rust_files,
    },
    utils::read_or_refuse,
    *,
};

pub(crate) use read_snapshots::extended_tables::extended_tables;
pub use read_snapshots::parse_create_file::parse_create_file;
pub(crate) use read_snapshots::read_all::read_all;
pub(crate) use read_snapshots::read_all_enum_snapshots::read_all_enum_snapshots;
pub(crate) use read_snapshots::read_all_snapshots::read_all_snapshots;
pub use read_snapshots::read_enum_snapshots::read_enum_snapshots;
pub(crate) use read_snapshots::read_extend::read_extend;
pub(crate) use read_snapshots::read_extend_snapshots::read_extend_snapshots;
pub(crate) use read_snapshots::read_snapshot::read_snapshot;
pub(crate) use read_snapshots::records_lengths::records_lengths;
pub use snapshot_paths::enum_snapshot_dir::enum_snapshot_dir;
pub use snapshot_paths::enum_snapshot_file_path::enum_snapshot_file_path;
pub use snapshot_paths::extend_snapshot_dir::extend_snapshot_dir;
pub use snapshot_paths::extend_snapshot_file_path::extend_snapshot_file_path;
pub use snapshot_paths::former_snapshot_dir::former_snapshot_dir;
pub use snapshot_paths::snapshot_dir::snapshot_dir;
pub use snapshot_paths::snapshot_file_path::snapshot_file_path;
pub use snapshot_paths::table_snapshot_on_disk::table_snapshot_on_disk;
