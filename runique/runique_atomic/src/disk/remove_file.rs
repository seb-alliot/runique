//! A file removed, whether it is there or not.
use std::{fs, io, path::Path};

/// Removes a file. A missing file is not an error, so a rollback can safely run twice.
pub fn remove(path: &Path) -> io::Result<()> {
    crate::disk::missing_is_done(fs::remove_file(path))
}
