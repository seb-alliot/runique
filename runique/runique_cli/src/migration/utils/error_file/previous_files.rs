use std::{
    fs,
    path::{Path, PathBuf},
};

/// The `.rs` files of `dir`, sorted by name: what a run before left in a
/// folder of the errors, or the files of the folder of the migrations. A
/// folder that is not there, or that can't be read, has none.
pub(crate) fn previous_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    files.sort();
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::tests::TempDir;

    #[test]
    fn only_the_rs_files_of_the_folder_are_listed_by_name() {
        let dir = TempDir::new();
        assert!(previous_files(&dir.join("absent")).is_empty());
        let errors = dir.join("errors");
        fs::create_dir_all(errors.join("folder.rs")).unwrap();
        for name in ["post.rs", "genre.rs", "notes.txt"] {
            fs::write(errors.join(name), "").unwrap();
        }
        assert_eq!(
            previous_files(&errors),
            [errors.join("genre.rs"), errors.join("post.rs")]
        );
    }
}
