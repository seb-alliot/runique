use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::{
    atomic::SourceItems,
    migration::{
        ParsedSchema, builder_data::read::collect_data::snapshots as snapshot,
        enum_snapshot_file_path, enums_of_schemas, extend_snapshot_file_path, read_enum_snapshots,
        table_snapshot_on_disk,
    },
};

/// The snapshot of an enum no table uses any more goes with the batch: its
/// type went with the last column that used it, and the same enum declared
/// again later is a new one. Computed in memory, on the snapshots as `batch`
/// leaves them: the ones on disk, each replaced by what the batch writes or
/// takes away. A project without any enum snapshot has nothing to look for:
/// its other snapshots are not read.
pub(crate) fn drop_unused_enum_snapshots(
    migrations_path: &str,
    batch: &mut Vec<(PathBuf, SourceItems)>,
) -> Result<()> {
    let written = |folder: &str| -> Vec<(PathBuf, String)> {
        batch
            .iter()
            .filter_map(|(path, source)| match source {
                SourceItems::Bytes(content) if path.parent() == Some(Path::new(folder)) => {
                    Some((path.clone(), String::from_utf8_lossy(content).into_owned()))
                }
                SourceItems::Bytes(_) | SourceItems::File(_) | SourceItems::Remove => None,
            })
            .collect()
    };

    // The enums that have a snapshot once the batch is written: (its file,
    // its name, whether the file is on disk already).
    let mut recorded: Vec<(PathBuf, String, bool)> = read_enum_snapshots(migrations_path)?
        .into_iter()
        .map(|found| {
            let path = enum_snapshot_file_path(migrations_path, &found.name);
            (PathBuf::from(path), found.name, true)
        })
        .collect();
    for (path, _) in written(&snapshot::enum_snapshot_dir(migrations_path)) {
        if let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
            && !recorded.iter().any(|(known, ..)| *known == path)
        {
            recorded.push((path.clone(), name.to_string(), false));
        }
    }
    if recorded.is_empty() {
        return Ok(());
    }

    // The tables and the extensions, as their snapshots will be.
    let mut tables: Vec<ParsedSchema> = Vec::new();
    let of_models: Vec<(String, ParsedSchema)> = snapshot::read_all(migrations_path)?
        .into_iter()
        .map(|schema| {
            (
                table_snapshot_on_disk(migrations_path, &schema.table_name),
                schema,
            )
        })
        .collect();
    let of_extensions: Vec<(String, ParsedSchema)> = snapshot::read_extend(migrations_path)?
        .into_iter()
        .map(|schema| {
            (
                extend_snapshot_file_path(migrations_path, &schema.table_name),
                schema,
            )
        })
        .collect();
    for (folder, on_disk) in [
        (snapshot::snapshot_dir(migrations_path), of_models),
        (
            snapshot::extend_snapshot_dir(migrations_path),
            of_extensions,
        ),
    ] {
        tables.extend(
            on_disk
                .into_iter()
                .filter(|(path, _)| !batch.iter().any(|(planned, _)| planned == Path::new(path)))
                .map(|(_, schema)| schema),
        );
        for (_, content) in written(&folder) {
            tables
                .push(crate::migration::builder_data::read::treat::parse_seaorm_source(&content)?);
        }
    }
    let used = enums_of_schemas(&tables);

    for (path, name, on_disk) in recorded {
        if used.iter().any(|known| known.name == name) {
            continue;
        }
        batch.retain(|(planned, _)| *planned != path);
        if on_disk {
            batch.push((path, SourceItems::Remove));
        }
    }
    Ok(())
}
