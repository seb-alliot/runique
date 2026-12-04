use std::{io, path::PathBuf};

use crate::atomic::{AtomicBuilder, SourceItems};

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
