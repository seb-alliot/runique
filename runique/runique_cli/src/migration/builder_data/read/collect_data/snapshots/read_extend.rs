use super::*;

/// The snapshots of `snapshots/runique/`: what the project's `extend!{}`
/// blocks added to the framework's tables, as last applied, once they are
/// read (`read_extend_snapshots`) and what could not be read is refused
/// (`validate_files`).
pub(crate) fn read_extend(migrations_path: &str) -> Result<Vec<ParsedSchema>> {
    let mut unreadable = Vec::new();
    let snapshots = read_extend_snapshots(migrations_path, &mut unreadable);
    validate_files(unreadable)?;
    Ok(snapshots.into_iter().map(|read| read.schema).collect())
}
