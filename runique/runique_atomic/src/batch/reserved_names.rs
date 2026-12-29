//! The names a batch keeps for its temp files and its backups.
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

use crate::journal;

const TEMP_SUFFIX: &str = "tmp";
const BACKUP_SUFFIX: &str = "bak";

/// Where the new content of `path` waits before it is placed.
pub(crate) fn temp_of(path: &Path) -> PathBuf {
    with_suffix(path, TEMP_SUFFIX)
}

/// Where the original of `path` is kept while the batch runs.
pub(crate) fn backup_of(path: &Path) -> PathBuf {
    with_suffix(path, BACKUP_SUFFIX)
}

/// Whether `name` is one the batch gives its own files.
pub(crate) fn is_reserved(name: &OsStr) -> bool {
    let name = name.to_string_lossy();
    [TEMP_SUFFIX, BACKUP_SUFFIX]
        .iter()
        .any(|suffix| name.ends_with(&format!(".runique-{suffix}")))
        || name == journal::NAME
}

/// `dir/name.ext` becomes `dir/name.ext.runique-tmp`: same directory, hence same filesystem.
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".runique-{suffix}"));
    PathBuf::from(name)
}
