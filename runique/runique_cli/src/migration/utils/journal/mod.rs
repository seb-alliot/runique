use std::{io, path::PathBuf};

use crate::atomic::{AtomicBuilder, SourceItems};

/// The batch that writes `files` all or nothing: an existing file is replaced
/// with a backup kept, the journal is kept in `migrations_path` so that a cut
/// run can be repaired, and the entities folder `entities_path`, when given,
/// may hold files of the batch too.
pub(crate) fn journal(
    migrations_path: &str,
    entities_path: Option<&str>,
    files: Vec<(PathBuf, SourceItems)>,
) -> io::Result<AtomicBuilder> {
    let mut batch = AtomicBuilder::modify().journal(migrations_path);
    if let Some(entities) = entities_path {
        batch = batch.beside(entities);
    }
    for (path, source) in files {
        batch = batch.add(path, source, false)?;
    }
    Ok(batch)
}
