//! The files of a folder and of its sub-folders.
use std::path::{Path, PathBuf};

use anyhow::Result;

use super::read_rust_tree::read_rust_tree;
use crate::migration::utils::read_or_refuse;

/// The `.rs` files of `dir` and of its sub-folders, sorted by path, once
/// what could not be listed is refused: two steps of the read, one after the
/// other (`read_rust_tree`, `validate_files`).
pub(crate) fn rust_tree(dir: &Path) -> Result<Vec<PathBuf>> {
    read_or_refuse(|unreadable| read_rust_tree(dir, unreadable))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::atomic::tests::TempDir;

    #[test]
    fn the_files_of_the_sub_folders_come_with_the_others() {
        let dir = TempDir::new();
        fs::create_dir(dir.join("blog")).unwrap();
        fs::write(dir.join("blog/post.rs"), "").unwrap();
        fs::write(dir.join("author.rs"), "").unwrap();

        let files = rust_tree(dir.path()).unwrap();

        assert_eq!(
            files,
            [dir.join("author.rs"), dir.join("blog").join("post.rs")]
        );
    }

    #[test]
    fn what_cannot_be_listed_is_refused() {
        let dir = TempDir::new();
        fs::create_dir_all(dir.join("blog/archive.rs")).unwrap();

        let error = rust_tree(dir.path()).unwrap_err().to_string();

        assert!(error.contains("archive.rs"), "{error}");
    }
}
