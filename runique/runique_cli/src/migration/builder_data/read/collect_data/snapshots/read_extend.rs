use super::*;

/// The snapshots of `snapshots/runique/`: what the project's `extend!{}`
/// blocks added to the framework's tables, as last applied.
pub(crate) fn read_extend(migrations_path: &str) -> Result<Vec<ParsedSchema>> {
    Ok(read_extend_snapshots(migrations_path)?
        .into_iter()
        .map(|read| read.schema)
        .collect())
}
