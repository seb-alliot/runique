use crate::migration::builder_data::read::collect_data::snapshots::*;

/// The tables of `snapshots/tables/`, the ones Runique migrated for a model, once
/// every snapshot was read (`read_all_snapshots`) and what could not be read
/// is refused (`validate_files`).
pub(crate) fn read_all(migrations_path: &str) -> Result<Vec<ParsedSchema>> {
    let snapshots = read_or_refuse(|unreadable| read_all_snapshots(migrations_path, unreadable))?;
    Ok(snapshots.into_iter().map(|read| read.schema).collect())
}
