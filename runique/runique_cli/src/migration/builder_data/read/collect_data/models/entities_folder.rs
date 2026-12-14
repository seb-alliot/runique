//! The entities folder as `makemigrations` declares it: its `mod.rs` and the
//! `.rs` files of the folder and of its sub-folders.
use std::{
    fs,
    io::ErrorKind,
    path::{Component, Path, PathBuf},
};

use super::read_rust_tree::read_rust_tree;
use crate::utils::Refusal;

/// The entities folder, as it is read.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct EntitiesFolder {
    /// The folder, as the project names it.
    pub(crate) path: String,
    /// What its `mod.rs` holds; `None` when there is no `mod.rs`.
    pub(crate) declarations: Option<String>,
    /// The `.rs` files of the folder and of its sub-folders, `mod.rs` files
    /// included, sorted by path.
    pub(crate) files: Vec<PathBuf>,
}

impl EntitiesFolder {
    /// Reads the folder `entities_path`. A `mod.rs` that is there but can't
    /// be read is noted in `unreadable`, never taken for a missing one: a new
    /// `mod.rs` would be planned over it. What can't be listed in the folder
    /// is noted by the reading of the models, which goes through the same
    /// folders: it isn't noted twice.
    pub(crate) fn read(entities_path: &str, unreadable: &mut Vec<anyhow::Error>) -> Self {
        let mod_file = Path::new(entities_path).join("mod.rs");
        let declarations = match fs::read_to_string(&mod_file) {
            Ok(content) => Some(content),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => {
                unreadable.push(
                    anyhow::Error::new(error).context(
                        Refusal::new(
                            runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
                            [mod_file.display()],
                        )
                        .about_file(mod_file.display()),
                    ),
                );
                None
            }
        };
        let files = read_rust_tree(Path::new(entities_path), &mut Vec::new());
        Self {
            path: entities_path.to_string(),
            declarations,
            files,
        }
    }

    /// The path of its `mod.rs`.
    pub(crate) fn mod_file(&self) -> PathBuf {
        Path::new(&self.path).join("mod.rs")
    }

    /// The files that are modules of the folder, each by its path from the
    /// folder, `/` between the folders: every `.rs` file but the `mod.rs`
    /// files, in the order of `files`.
    pub(crate) fn modules(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|path| path.file_name().and_then(|n| n.to_str()) != Some("mod.rs"))
            .filter_map(|path| self.relative(path))
            .collect()
    }

    /// Whether `relative`, a path from the folder with `/` between the
    /// folders, is one of its `.rs` files.
    pub(crate) fn holds(&self, relative: &str) -> bool {
        self.files
            .iter()
            .any(|path| self.relative(path).as_deref() == Some(relative))
    }

    fn relative(&self, path: &Path) -> Option<String> {
        let inside = path.strip_prefix(&self.path).ok()?;
        let parts: Option<Vec<&str>> = inside
            .components()
            .map(|component| match component {
                Component::Normal(part) => part.to_str(),
                _ => None,
            })
            .collect();
        Some(parts?.join("/"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::tests::TempDir;

    fn folder(dir: &TempDir) -> String {
        dir.path().display().to_string()
    }

    // The `mod.rs` as it is, and every `.rs` file of the tree; the modules
    // are those files without the `mod.rs` files, by their path from the
    // folder.
    #[test]
    fn the_folder_is_read_with_its_mod_and_its_sub_folders() {
        let dir = TempDir::new();
        fs::create_dir_all(dir.join("users/admin")).unwrap();
        for name in [
            "mod.rs",
            "post.rs",
            "users/author.rs",
            "users/mod.rs",
            "users/admin/role.rs",
            "notes.txt",
        ] {
            fs::write(dir.join(name), "").unwrap();
        }
        fs::write(dir.join("mod.rs"), "pub mod post;\n").unwrap();

        let mut unreadable = Vec::new();
        let read = EntitiesFolder::read(&folder(&dir), &mut unreadable);

        assert!(unreadable.is_empty());
        assert_eq!(read.declarations.as_deref(), Some("pub mod post;\n"));
        assert_eq!(read.mod_file(), dir.join("mod.rs"));
        assert_eq!(
            read.modules(),
            ["post.rs", "users/admin/role.rs", "users/author.rs"]
        );
        assert!(read.holds("users/mod.rs"));
        assert!(!read.holds("users/gone.rs"));
    }

    #[test]
    fn a_folder_without_mod_has_no_declarations() {
        let dir = TempDir::new();
        fs::write(dir.join("post.rs"), "").unwrap();

        let mut unreadable = Vec::new();
        let read = EntitiesFolder::read(&folder(&dir), &mut unreadable);

        assert!(unreadable.is_empty());
        assert_eq!(read.declarations, None);
        assert_eq!(read.modules(), ["post.rs"]);
    }

    // A `mod.rs` that can't be read is noted, never taken for a missing one.
    #[test]
    fn a_mod_that_cannot_be_read_is_noted() {
        let dir = TempDir::new();
        fs::create_dir(dir.join("mod.rs")).unwrap();

        let mut unreadable = Vec::new();
        let read = EntitiesFolder::read(&folder(&dir), &mut unreadable);

        assert_eq!(read.declarations, None);
        assert_eq!(unreadable.len(), 1);
        assert!(unreadable[0].to_string().contains("mod.rs"));
    }
}
