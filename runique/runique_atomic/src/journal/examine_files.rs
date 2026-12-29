//! Compares the files with the journal before a repair touches them.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::journal_file::{Journal, NAME, TEMP_NAME, exists, invalid, read};
use crate::{
    batch::{
        batch_items::{AtomicStep, ItemsPath, PathManager, SourceItems},
        reserved_names::{backup_of, temp_of},
    },
    disk,
};

/// What a repair is about to do, once every file has been looked at and
/// nothing touched yet.
pub(crate) struct Repair {
    /// The batch as the cut left it: each file at the step whose rollback, or
    /// cleanup, does what the disk needs.
    pub(crate) manager: PathManager,
    /// Every file was in place: the batch is finished, not undone.
    pub(crate) placed: bool,
    /// Backups that hold the very content still at `path`: dropped first.
    pub(crate) spare_backups: Vec<PathBuf>,
}

/// Reads the journal of `dir` and looks at every file it names, without
/// touching any: the whole disk is known to be in a state a cut can leave
/// before the first thing is put back.
pub(crate) fn examine(dir: &Path, beside: Option<&Path>) -> io::Result<Option<Repair>> {
    let Some(journal) = read(dir)? else {
        return Ok(None);
    };
    let mut items = Vec::with_capacity(journal.files.len());
    let mut spare_backups = Vec::new();
    let mut unexpected = Vec::new();
    for file in &journal.files {
        let root = if file.beside {
            // Only a command that has a second folder writes such a journal.
            beside.ok_or_else(|| {
                invalid(
                    io::ErrorKind::InvalidData,
                    &dir.join(NAME),
                    runique_i18n::keys::crates::atomic::error::JOURNAL_FORGED,
                )
            })?
        } else {
            dir
        };
        let path = root.join(&file.path);
        stays_inside(root, &path)?;
        let (temp_path, backup_path) = (temp_of(&path), backup_of(&path));
        let step = if journal.placed {
            AtomicStep::Done
        } else {
            match found(&path, &temp_path, &backup_path, file.existed)? {
                Ok(Found::Placed) if !file.existed => AtomicStep::Placed,
                Ok(Found::Placed | Found::Nothing | Found::Original) => AtomicStep::Prepared,
                Ok(Found::OriginalAndBackup) => {
                    spare_backups.push(backup_path.clone());
                    AtomicStep::Prepared
                }
                Err(reason) => {
                    unexpected.push(runique_i18n::tf(reason, &[path.display()]));
                    AtomicStep::Waiting
                }
            }
        };
        items.push((
            path.clone(),
            ItemsPath {
                path,
                temp_path,
                backup_path,
                private_file: false,
                source: SourceItems::Bytes(Vec::new()),
                step,
            },
        ));
    }
    if !journal.placed {
        unexpected.extend(strangers(dir, &journal)?);
    }
    if !unexpected.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            unexpected.join("\n"),
        ));
    }
    Ok(Some(Repair {
        manager: PathManager {
            items: items.into_iter().collect(),
            created_dirs: journal
                .dirs
                .iter()
                .map(|created| dir.join(created))
                .collect(),
            journal: Some(dir.to_path_buf()),
            beside: beside.map(Path::to_path_buf),
        },
        placed: journal.placed,
        spare_backups,
    }))
}

/// What a cut left at `path`.
enum Found {
    /// Nothing: the original, if there was one, is in the backup.
    Nothing,
    /// The batch's own content, the same as its temp file.
    Placed,
    /// The original, never reached.
    Original,
    /// The original, and a backup that holds the very same content: the cut
    /// came right after the backup was made.
    OriginalAndBackup,
}

/// Tells what is at `path` by comparing it with the batch's two other files,
/// or, as a translation key, why it is none of the states a cut can leave.
fn found(
    path: &Path,
    temp_path: &Path,
    backup_path: &Path,
    existed: bool,
) -> io::Result<Result<Found, &'static str>> {
    let backup = exists(backup_path)?;
    if !existed && backup {
        return Ok(Err(runique_i18n::keys::crates::atomic::error::STRAY_BACKUP));
    }
    if !exists(path)? {
        return Ok(if existed && !backup {
            Err(runique_i18n::keys::crates::atomic::error::GONE)
        } else {
            Ok(Found::Nothing)
        });
    }
    if disk::same(path, temp_path)? {
        return Ok(Ok(Found::Placed));
    }
    if !existed {
        return Ok(Err(runique_i18n::keys::crates::atomic::error::NOT_CREATED));
    }
    if !backup {
        return Ok(Ok(Found::Original));
    }
    Ok(if disk::same(path, backup_path)? {
        Ok(Found::OriginalAndBackup)
    } else {
        Err(runique_i18n::keys::crates::atomic::error::CHANGED)
    })
}

/// What sits in a folder the batch created without being one of its files:
/// that folder could then not be taken away with the rest.
fn strangers(dir: &Path, journal: &Journal) -> io::Result<Vec<String>> {
    let mut known = vec![dir.join(NAME), dir.join(TEMP_NAME)];
    // The folders the batch created are all under `dir`: so are their files.
    for file in journal.files.iter().filter(|file| !file.beside) {
        let path = dir.join(&file.path);
        known.extend([temp_of(&path), backup_of(&path), path]);
    }
    known.extend(journal.dirs.iter().map(|created| dir.join(created)));
    let mut strangers = Vec::new();
    for created in &journal.dirs {
        let entries = match fs::read_dir(dir.join(created)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        for entry in entries {
            let path = entry?.path();
            if !known.contains(&path) {
                strangers.push(runique_i18n::tf(
                    runique_i18n::keys::crates::atomic::error::STRANGER,
                    &[path.display()],
                ));
            }
        }
    }
    Ok(strangers)
}

/// A folder of the project replaced by a symlink would lead the repair out of
/// the journal's folder: where the file really is must still be under it.
fn stays_inside(dir: &Path, path: &Path) -> io::Result<()> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    // A folder that can't be resolved, missing or unreachable, leads nowhere:
    // whatever looks at the file next fails on it, before anything is touched.
    let Ok(real) = fs::canonicalize(parent) else {
        return Ok(());
    };
    if real.starts_with(fs::canonicalize(dir)?) {
        Ok(())
    } else {
        Err(invalid(
            io::ErrorKind::InvalidData,
            path,
            runique_i18n::keys::crates::atomic::error::MOVED_OUT,
        ))
    }
}
