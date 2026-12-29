//! A source on another filesystem: copied, since it cannot be linked.
use std::{
    fs,
    path::{Path, PathBuf},
};

use super::{
    TempDir,
    laid_out_files::{already_exists, read, write},
};
use crate::batch::batch_items::{AtomicBuilder, SourceItems};

/// A file on another filesystem than the temp folder's (`/dev/shm` is kept in
/// memory), removed on drop: a hard link can't reach it, so placing it has to
/// fall back on a copy. `None` where both sit on the same filesystem, or where
/// there is no `/dev/shm`: the test then has nothing to check.
#[cfg(target_os = "linux")]
pub(crate) struct Elsewhere(pub(crate) PathBuf);

#[cfg(target_os = "linux")]
impl Elsewhere {
    pub(crate) fn new(content: &str) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;
        let shared = Path::new("/dev/shm");
        let here = fs::metadata(std::env::temp_dir()).ok()?.dev();
        if fs::metadata(shared).ok()?.dev() == here {
            return None;
        }
        let path = shared.join(format!("rq_atomic_{}", uuid::Uuid::new_v4()));
        fs::write(&path, content).ok()?;
        Some(Self(path))
    }
}

#[cfg(target_os = "linux")]
impl Drop for Elsewhere {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

// The whole batch on a source that can't be hard-linked: the content is
// copied, the source stays, and nothing of the batch's own is left.
#[cfg(target_os = "linux")]
#[test]
fn a_file_source_on_another_filesystem_is_copied() {
    let Some(source) = Elsewhere::new("upload") else {
        return;
    };
    let dir = TempDir::new();

    AtomicBuilder::create()
        .add(
            dir.join("made/final.bin"),
            SourceItems::File(source.0.clone()),
            false,
        )
        .unwrap()
        .start()
        .unwrap();

    assert_eq!(read(&dir.join("made/final.bin")), "upload");
    assert_eq!(read(&source.0), "upload");
    assert_eq!(dir.entries(), ["made", "made/final.bin"]);
}

// The same, with a file already at the destination: never written over,
// whether the content would have been linked or copied.
#[cfg(target_os = "linux")]
#[test]
fn a_file_source_on_another_filesystem_never_overwrites() {
    let Some(source) = Elsewhere::new("upload") else {
        return;
    };
    let dir = TempDir::new();
    write(&dir.join("final.bin"), "mine");

    let outcome = AtomicBuilder::create()
        .add(
            dir.join("final.bin"),
            SourceItems::File(source.0.clone()),
            false,
        )
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(read(&dir.join("final.bin")), "mine");
    assert_eq!(dir.entries(), ["final.bin"]);
}
