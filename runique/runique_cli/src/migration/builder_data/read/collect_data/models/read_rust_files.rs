use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Context;

use crate::utils::Refusal;

/// The `.rs` files of `dir`, sorted by name. What can't be listed is noted
/// in `unreadable` and the reading goes on: the folder itself, one of its
/// entries, and a folder named like a file (`archive.rs/`), which skipped in
/// silence would hide a mistake the developer can fix in a second.
pub(crate) fn read_rust_files(dir: &Path, unreadable: &mut Vec<anyhow::Error>) -> Vec<PathBuf> {
    let entries = match fs::read_dir(dir).with_context(|| {
        Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_DIRECTORY,
            [dir.display()],
        )
        .about_file(dir.display())
    }) {
        Ok(entries) => entries,
        Err(reason) => {
            unreadable.push(reason);
            return Vec::new();
        }
    };
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let path = match entry {
            Ok(entry) => entry.path(),
            Err(reason) => {
                unreadable.push(reason.into());
                continue;
            }
        };
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        if path.is_dir() {
            unreadable.push(anyhow::Error::new(
                Refusal::new(
                    runique_i18n::keys::cli::makemigrations::error::FOLDER_NAMED_RS,
                    [path.display()],
                )
                .about_file(path.display()),
            ));
            continue;
        }
        files.push(path);
    }
    files.sort();
    files
}
