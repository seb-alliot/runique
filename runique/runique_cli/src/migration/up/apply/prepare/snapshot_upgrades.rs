use std::path::PathBuf;

use super::{extend_snapshot_content, generate_snapshot_file};
use crate::migration::{extend_snapshot_file_path, snapshot_file_path, types::ParsedSchema};

/// The snapshots written before column lengths were recorded, written again
/// once, from the model (or the `extend!{}` block) as it is, so that later
/// length changes are compared instead of taken from the model for ever. No
/// migration. `old_tables` and `old_extensions` name the tables whose
/// snapshot doesn't record lengths; a snapshot the batch already writes or
/// takes away (`taken`) is left to it, and one without a model is left as
/// it is.
pub(crate) fn snapshot_upgrades(
    migrations_path: &str,
    models: &[ParsedSchema],
    extensions: &[ParsedSchema],
    old_tables: &[String],
    old_extensions: &[String],
    taken: &[PathBuf],
) -> Vec<(PathBuf, String)> {
    let free = |path: &PathBuf| !taken.contains(path);
    let of_models = models
        .iter()
        .filter(|model| old_tables.contains(&model.table_name))
        .map(|model| {
            (
                PathBuf::from(snapshot_file_path(migrations_path, &model.table_name)),
                generate_snapshot_file(model),
            )
        });
    let of_extensions = extensions
        .iter()
        .filter(|block| old_extensions.contains(&block.table_name))
        .map(|block| {
            (
                PathBuf::from(extend_snapshot_file_path(
                    migrations_path,
                    &block.table_name,
                )),
                extend_snapshot_content(block),
            )
        });
    of_models
        .chain(of_extensions)
        .filter(|(path, _)| free(path))
        .collect()
}
