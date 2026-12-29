//! Files written by hand, for a batch to find on the disk.
use std::{fs, io, path::Path};

use super::TempDir;
use crate::batch::batch_items::{AtomicStep, ItemsPath, SourceItems};

pub(super) fn bytes(text: &str) -> SourceItems {
    SourceItems::Bytes(text.as_bytes().to_vec())
}

pub(super) fn write(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
}

pub(crate) fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

#[cfg(unix)]
pub(crate) fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

/// The file `file.txt` of `dir`, with nothing on disk yet.
pub(super) fn item(dir: &TempDir, source: SourceItems) -> ItemsPath {
    ItemsPath {
        path: dir.join("file.txt"),
        temp_path: dir.join("file.txt.runique-tmp"),
        backup_path: dir.join("file.txt.runique-bak"),
        private_file: false,
        source,
        step: AtomicStep::Waiting,
    }
}

/// Puts the disk in a given state: each `Some` is written, each `None` stays absent.
pub(super) fn lay_out(
    item: &ItemsPath,
    path: Option<&str>,
    temp: Option<&str>,
    backup: Option<&str>,
) {
    for (target, text) in [
        (&item.path, path),
        (&item.temp_path, temp),
        (&item.backup_path, backup),
    ] {
        if let Some(text) = text {
            write(target, text);
        }
    }
}

pub(super) fn refused(outcome: io::Result<AtomicStep>) -> bool {
    matches!(outcome, Err(error) if error.kind() == io::ErrorKind::InvalidInput)
}

pub(super) fn already_exists<T>(outcome: io::Result<T>) -> bool {
    matches!(outcome, Err(error) if error.kind() == io::ErrorKind::AlreadyExists)
}

pub(super) const PATH: &str = "file.txt";
pub(super) const TEMP: &str = "file.txt.runique-tmp";
pub(super) const BACKUP: &str = "file.txt.runique-bak";
