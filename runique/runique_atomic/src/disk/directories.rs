//! The folders a batch creates, and takes back.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Creates `dir` and its missing parents, recording each on it creates.
pub(crate) fn create_dirs(dir: &Path, created: &mut Vec<PathBuf>) -> io::Result<()> {
    if dir.as_os_str().is_empty() || dir.try_exists()? {
        return Ok(());
    }
    if let Some(parent) = dir.parent() {
        create_dirs(parent, created)?;
    }
    fs::create_dir(dir)?;
    created.push(dir.to_path_buf());
    Ok(())
}

/// Removes an empty directory. Already goe is not an error.
pub(crate) fn remove_dir(dir: &Path) -> io::Result<()> {
    crate::disk::missing_is_done(fs::remove_dir(dir))
}
