use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use super::read_rust_files::read_rust_files;

/// The `.rs` files of `dir` and of its sub-folders, sorted by path: a model
/// put in a sub-folder is organised, not taken away. Each folder is read by
/// `read_rust_files`, which notes in `unreadable` what can't be listed and
/// refuses a folder named like a file (`archive.rs/`). A folder reached twice,
/// through a link, is read once.
pub(crate) fn read_rust_tree(dir: &Path, unreadable: &mut Vec<anyhow::Error>) -> Vec<PathBuf> {
    let mut visited = HashSet::new();
    let mut files = Vec::new();
    walk(dir, unreadable, &mut visited, &mut files);
    files.sort();
    files
}

fn walk(
    dir: &Path,
    unreadable: &mut Vec<anyhow::Error>,
    visited: &mut HashSet<PathBuf>,
    files: &mut Vec<PathBuf>,
) {
    // A folder that can't be resolved is read anyway: `read_rust_files`
    // notes why it can't be.
    let real = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    if !visited.insert(real) {
        return;
    }
    files.extend(read_rust_files(dir, unreadable));
    for sub in sub_folders(dir) {
        walk(&sub, unreadable, visited, files);
    }
}

/// The sub-folders of `dir` to read, sorted. What can't be listed was noted
/// by `read_rust_files` on the same folder; a folder named like a `.rs` file
/// was refused there, and is not read as a folder.
fn sub_folders(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir() && path.extension().is_none_or(|ext| ext != "rs"))
        .collect();
    folders.sort();
    folders
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::tests::TempDir;

    fn relative(dir: &TempDir, files: &[PathBuf]) -> Vec<String> {
        files
            .iter()
            .map(|path| {
                path.strip_prefix(dir.path())
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect()
    }

    // The files of the folder and of every sub-folder, `mod.rs` included,
    // sorted by path; what isn't a `.rs` file is left out at every level.
    #[test]
    fn the_rust_files_of_every_sub_folder_come_sorted() {
        let dir = TempDir::new();
        fs::create_dir_all(dir.join("blog/drafts")).unwrap();
        fs::create_dir(dir.join("users")).unwrap();
        for name in [
            "zebra.rs",
            "mod.rs",
            "notes.txt",
            "blog/mod.rs",
            "blog/post.rs",
            "blog/notes.txt",
            "blog/drafts/draft.rs",
            "users/author.rs",
        ] {
            fs::write(dir.join(name), "").unwrap();
        }

        let mut unreadable = Vec::new();
        let files = read_rust_tree(dir.path(), &mut unreadable);

        assert!(unreadable.is_empty());
        assert_eq!(
            relative(&dir, &files),
            [
                "blog/drafts/draft.rs",
                "blog/mod.rs",
                "blog/post.rs",
                "mod.rs",
                "users/author.rs",
                "zebra.rs",
            ]
        );
    }

    // A folder named like a `.rs` file, at any depth, is refused by its
    // name and not read as a folder; the rest is still read.
    #[test]
    fn a_folder_named_like_a_rust_file_is_refused_at_any_depth() {
        let dir = TempDir::new();
        fs::create_dir_all(dir.join("blog/archive.rs")).unwrap();
        fs::write(dir.join("blog/archive.rs/hidden.rs"), "").unwrap();
        fs::write(dir.join("blog/post.rs"), "").unwrap();

        let mut unreadable = Vec::new();
        let files = read_rust_tree(dir.path(), &mut unreadable);

        assert_eq!(relative(&dir, &files), ["blog/post.rs"]);
        assert_eq!(unreadable.len(), 1);
        let error = unreadable[0].to_string();
        assert!(error.contains("archive.rs"), "{error}");
    }

    #[test]
    fn a_folder_that_cannot_be_read_is_noted() {
        let dir = TempDir::new();
        let mut unreadable = Vec::new();

        let files = read_rust_tree(&dir.join("nowhere"), &mut unreadable);

        assert!(files.is_empty());
        assert_eq!(unreadable.len(), 1);
        assert!(unreadable[0].to_string().contains("nowhere"));
    }

    // A link back to a folder already read doesn't read it again, and
    // doesn't loop.
    #[cfg(unix)]
    #[test]
    fn a_folder_reached_twice_through_a_link_is_read_once() {
        let dir = TempDir::new();
        fs::create_dir(dir.join("blog")).unwrap();
        fs::write(dir.join("blog/post.rs"), "").unwrap();
        std::os::unix::fs::symlink(dir.path(), dir.join("blog/back")).unwrap();

        let mut unreadable = Vec::new();
        let files = read_rust_tree(dir.path(), &mut unreadable);

        assert!(unreadable.is_empty());
        assert_eq!(relative(&dir, &files), ["blog/post.rs"]);
    }
}
