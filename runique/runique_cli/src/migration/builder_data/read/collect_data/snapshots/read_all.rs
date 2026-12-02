use super::*;

/// The tables of `snapshots/`, the ones Runique migrated for a model, once
/// every snapshot was read (`read_all_snapshots`) and what could not be read
/// is refused (`validate_files`).
pub(crate) fn read_all(migrations_path: &str) -> Result<Vec<ParsedSchema>> {
    let mut unreadable = Vec::new();
    let snapshots = read_all_snapshots(migrations_path, &mut unreadable);
    validate_files(unreadable)?;
    Ok(snapshots.into_iter().map(|read| read.schema).collect())
}
