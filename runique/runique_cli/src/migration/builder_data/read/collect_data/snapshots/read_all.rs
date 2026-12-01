use super::*;

/// The tables of `snapshots/`, the ones Runique migrated for a model, once
/// every snapshot was read and checked (`read_all_snapshots`).
pub(crate) fn read_all(migrations_path: &str) -> Result<Vec<ParsedSchema>> {
    Ok(read_all_snapshots(migrations_path)?
        .into_iter()
        .map(|read| read.schema)
        .collect())
}
