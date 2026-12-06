use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Result;

use crate::{
    atomic::SourceItems,
    migration::{
        builder_data::read::collect_data::models::rust_files::rust_files, former_snapshot_dir,
        snapshot_file_path,
    },
};

/// The table snapshots of `snapshots/` itself, written before they had their
/// own folder, moved into `snapshots/tables/` with the batch: each one leaves
/// the former folder, and goes into `snapshots/tables/` as it was written
/// unless the batch writes it there already, or `snapshots/tables/` holds the
/// table (the read left the former one out). One the batch takes away
/// already is left to it. No migration.
pub(crate) fn moved_table_snapshots(
    migrations_path: &str,
    batch: &[(PathBuf, SourceItems)],
) -> Result<Vec<(PathBuf, SourceItems)>> {
    let former = former_snapshot_dir(migrations_path);
    if !Path::new(&former).is_dir() {
        return Ok(Vec::new());
    }
    let planned = |path: &Path| batch.iter().any(|(known, _)| known == path);
    let mut moves = Vec::new();
    for path in rust_files(Path::new(&former))? {
        if planned(&path) {
            continue;
        }
        let Some(table) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let moved = PathBuf::from(snapshot_file_path(migrations_path, table));
        if !moved.exists() && !planned(&moved) {
            moves.push((moved, SourceItems::Bytes(fs::read(&path)?)));
        }
        moves.push((path, SourceItems::Remove));
    }
    Ok(moves)
}
