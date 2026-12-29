//! The journal on the disk: written, read, marked, removed.
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    batch::{batch_items::PathManager, reserved_names::is_reserved},
    disk,
};

pub(crate) const NAME: &str = ".runique-journal";
pub(super) const TEMP_NAME: &str = ".runique-journal.runique-tmp";

/// A batch as a cut may find it. Paths are relative to the journal's folder:
/// the batch is repaired wherever the command is run from.
#[derive(Serialize, Deserialize)]
pub(crate) struct Journal {
    /// Every file is in place and the cleanup may have removed backups: from
    /// here on the batch is finished, never undone.
    pub(crate) placed: bool,
    pub(crate) files: Vec<JournalFile>,
    /// Directories the batch created in the journal's folder, that folder
    /// included, outermost first.
    pub(crate) dirs: Vec<PathBuf>,
}

/// A file of the batch. Only its path is kept: where its temp file and its
/// backup are is worked out again, never read, so a journal can't point the
/// repair at anything else.
#[derive(Serialize, Deserialize)]
pub(crate) struct JournalFile {
    pub(crate) path: PathBuf,
    /// Whether something was at `path` before the batch.
    pub(crate) existed: bool,
    /// `path` is relative to the batch's second folder, not the journal's.
    #[serde(default)]
    pub(crate) beside: bool,
}

impl Journal {
    /// The batch `manager` is about to run, nothing placed yet.
    pub(crate) fn of(dir: &Path, manager: &PathManager) -> io::Result<Self> {
        let files = manager
            .items
            .values()
            .map(|item| {
                let (path, beside) = relative(dir, manager.beside.as_deref(), &item.path)?;
                Ok(JournalFile {
                    path,
                    existed: exists(&item.path)?,
                    beside,
                })
            })
            .collect::<io::Result<_>>()?;
        // Folders above the journal's own are not noted: made so that it could
        // exist, a repair leaves them, empty, where they are.
        let dirs = manager
            .created_dirs
            .iter()
            .filter_map(|created| created.strip_prefix(dir).ok())
            .map(Path::to_path_buf)
            .collect();
        Ok(Self {
            placed: false,
            files,
            dirs,
        })
    }
}

pub(super) fn invalid(kind: io::ErrorKind, path: &Path, reason: &str) -> io::Error {
    io::Error::new(kind, runique_i18n::tf(reason, &[path.display()]))
}

/// `path` as seen from `dir`, or from the second folder (then `true`). A batch
/// with a journal keeps to its folders: a path outside could not be found
/// again from another working directory.
fn relative(dir: &Path, beside: Option<&Path>, path: &Path) -> io::Result<(PathBuf, bool)> {
    let (inside, second) = match (
        path.strip_prefix(dir),
        beside.map(|folder| path.strip_prefix(folder)),
    ) {
        (Ok(inside), _) => (inside, false),
        (Err(_), Some(Ok(inside))) => (inside, true),
        _ => {
            return Err(invalid(
                io::ErrorKind::InvalidInput,
                path,
                runique_i18n::keys::crates::atomic::error::OUTSIDE_JOURNAL,
            ));
        }
    };
    if plain(inside) {
        Ok((inside.to_path_buf(), second))
    } else {
        Err(invalid(
            io::ErrorKind::InvalidInput,
            path,
            runique_i18n::keys::crates::atomic::error::LEAVES_JOURNAL,
        ))
    }
}

/// Only names, one after the other: nothing that climbs (`..`) or starts over
/// from a root, so `dir.join(path)` stays under `dir`.
fn plain(path: &Path) -> bool {
    path.components()
        .all(|part| matches!(part, Component::Normal(_)))
}

/// Whether anything is at `path`, a dangling symlink included.
pub(super) fn exists(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Writes the journal whole: a cut leaves the previous one or this one, never
/// half of it.
pub(crate) fn write(dir: &Path, journal: &Journal) -> io::Result<()> {
    let content = serde_json::to_vec_pretty(journal).map_err(io::Error::other)?;
    let temp = dir.join(TEMP_NAME);
    disk::write_temp(&temp, &content, false)?;
    fs::rename(&temp, dir.join(NAME))?;
    disk::sync_dir(dir)
}

/// The journal of `dir`, if a batch left one. It is read from the disk like
/// any other file: what it names is checked before anything is done with it.
pub(crate) fn read(dir: &Path) -> io::Result<Option<Journal>> {
    let path = dir.join(NAME);
    let content = match fs::read(&path) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let journal: Journal = serde_json::from_slice(&content).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{}: {error}", path.display()),
        )
    })?;
    let named_file = |file: &JournalFile| {
        plain(&file.path) && file.path.file_name().is_some_and(|name| !is_reserved(name))
    };
    if journal.files.iter().all(named_file) && journal.dirs.iter().all(|created| plain(created)) {
        Ok(Some(journal))
    } else {
        Err(invalid(
            io::ErrorKind::InvalidData,
            &path,
            runique_i18n::keys::crates::atomic::error::JOURNAL_FORGED,
        ))
    }
}

/// Marks the point of no return: every file is in place.
pub(crate) fn mark_placed(dir: &Path) -> io::Result<()> {
    let Some(mut journal) = read(dir)? else {
        return Err(invalid(
            io::ErrorKind::NotFound,
            dir,
            runique_i18n::keys::crates::atomic::error::NO_JOURNAL,
        ));
    };
    journal.placed = true;
    write(dir, &journal)
}

pub(crate) fn remove(dir: &Path) -> io::Result<()> {
    disk::remove(&dir.join(TEMP_NAME))?;
    disk::remove(&dir.join(NAME))
}

#[cfg(test)]
mod tests {
    use super::super::repair_batch::recover_from;
    use super::*;
    use crate::tests::TempDir;

    // Absent is an answer; a path that can't be looked at is an error.
    #[test]
    fn exists_tells_what_is_absent_from_what_it_cannot_reach() {
        let dir = TempDir::new();
        fs::write(dir.join("file"), "content").unwrap();

        assert!(exists(&dir.join("file")).unwrap());
        assert!(!exists(&dir.join("missing")).unwrap());
        // A path that goes through a file: Unix refuses it, Windows answers
        // "not found" as for any missing file.
        let through_a_file = exists(&dir.join("file/child"));
        if cfg!(windows) {
            assert!(!through_a_file.unwrap());
        } else {
            assert!(through_a_file.is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_dangling_symlink_is_something_at_the_path() {
        let dir = TempDir::new();
        std::os::unix::fs::symlink(dir.join("nowhere"), dir.join("link")).unwrap();

        assert!(exists(&dir.join("link")).unwrap());
    }

    // A directory where the journal is expected: not "no journal", which would
    // let the command go on over a batch that may be waiting.
    #[test]
    fn a_journal_that_cannot_be_read_is_not_an_absent_one() {
        let dir = TempDir::new();
        fs::create_dir(dir.join(NAME)).unwrap();

        assert!(read(dir.path()).is_err());
        assert!(recover_from(dir.path()).is_err());
        assert!(dir.join(NAME).is_dir());
    }

    // A folder the batch created can't be opened: what is in it is unknown,
    // so the repair stops rather than take the folder for an empty one.
    #[cfg(unix)]
    #[test]
    fn a_folder_the_repair_cannot_look_into_stops_it() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new();
        fs::create_dir(dir.join("made")).unwrap();
        let journal = Journal {
            placed: false,
            files: Vec::new(),
            dirs: vec![PathBuf::from("made")],
        };
        write(dir.path(), &journal).unwrap();
        fs::set_permissions(dir.join("made"), fs::Permissions::from_mode(0o000)).unwrap();

        let outcome = recover_from(dir.path());
        fs::set_permissions(dir.join("made"), fs::Permissions::from_mode(0o755)).unwrap();

        assert_eq!(outcome.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        assert!(dir.join("made").is_dir());
        assert!(dir.join(NAME).exists());
    }
}
