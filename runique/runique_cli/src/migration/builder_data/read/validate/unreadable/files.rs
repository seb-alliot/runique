use anyhow::Result;

/// Refuses the first thing the reading could not read, by the reason the
/// reading noted: a folder, a file, a model, an `extend!{}` block or a
/// snapshot.
pub(crate) fn validate_files(unreadable: Vec<anyhow::Error>) -> Result<()> {
    match unreadable.into_iter().next() {
        Some(reason) => Err(reason),
        None => Ok(()),
    }
}
