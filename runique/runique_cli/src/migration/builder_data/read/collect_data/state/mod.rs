//! Read 1.4: the folder of the migrations, as the batch of the run finds
//! it: `lib.rs`, the placeholder of `sea-orm-cli migrate init`, the files of
//! `errors/makemigrations/` and the files already there. Read once, here:
//! the steps after work on what was read, not on the disk.
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use super::CollectStatus;
use crate::{
    migration::{
        builder_data::read::collect_data::CollectModels,
        utils::{
            MAKEMIGRATIONS, errors_dir,
            lib_file::{SEA_ORM_CLI_PLACEHOLDER_MODULE, lib_path},
            migration_status::MigrationFile,
            previous_files,
        },
    },
    utils::Refusal,
};

/// The folder of the migrations, as it is read.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct MigrationsFolder {
    /// What `lib.rs` holds; `None` when there is no `lib.rs`.
    pub(crate) lib: Option<String>,
    /// The placeholder `sea-orm-cli migrate init` leaves is there.
    pub(crate) placeholder: bool,
    /// The files of `errors/makemigrations/`: a run refused nothing takes
    /// them away.
    pub(crate) errors: Vec<PathBuf>,
    /// The names of the `.rs` files of the folder.
    pub(crate) files: Vec<String>,
}

impl MigrationsFolder {
    /// Reads the folder `migrations_path`. A `lib.rs` that is there but
    /// can't be read is noted in `unreadable`, never taken for a missing one:
    /// a new `lib.rs` would be planned over it.
    pub(crate) fn read(migrations_path: &str, unreadable: &mut Vec<anyhow::Error>) -> Self {
        let lib_file = lib_path(migrations_path);
        let lib = match fs::read_to_string(&lib_file) {
            Ok(content) => Some(content),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => {
                unreadable.push(
                    anyhow::Error::new(error).context(
                        Refusal::new(
                            runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
                            [&lib_file],
                        )
                        .about_file(&lib_file),
                    ),
                );
                None
            }
        };
        let files: Vec<String> = previous_files(Path::new(migrations_path))
            .iter()
            .filter_map(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        let placeholder = files.contains(&format!("{SEA_ORM_CLI_PLACEHOLDER_MODULE}.rs"));
        Self {
            lib,
            placeholder,
            errors: previous_files(&errors_dir(migrations_path, MAKEMIGRATIONS)),
            files,
        }
    }
}

pub(in crate::migration::builder_data::read) struct CollectState {
    pub(in crate::migration::builder_data::read) declared: CollectModels,
    pub(in crate::migration::builder_data::read) migrations: Vec<MigrationFile>,
    /// The extended framework tables this database doesn't have yet.
    pub(in crate::migration::builder_data::read) tables_to_come: Vec<String>,
    pub(in crate::migration::builder_data::read) folder: MigrationsFolder,
}

impl CollectStatus {
    /// Reads the folder of the migrations. Nothing is refused here: a
    /// `lib.rs` that can't be read is noted.
    pub(in crate::migration::builder_data::read) fn collect_state(
        mut self,
        migrations_path: &str,
    ) -> CollectState {
        let folder = MigrationsFolder::read(migrations_path, &mut self.declared.unreadable);
        CollectState {
            declared: self.declared,
            migrations: self.migrations,
            tables_to_come: self.tables_to_come,
            folder,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{atomic::tests::TempDir, migration::tests::plan_src};

    #[test]
    fn the_folder_is_read_as_the_batch_finds_it() {
        let dir = TempDir::new();
        let path = plan_src(&dir, Some("// lib"));
        let errors = errors_dir(&path, MAKEMIGRATIONS);
        fs::create_dir_all(&errors).unwrap();
        fs::write(errors.join("shop.rs"), "").unwrap();
        fs::write(
            format!("{path}/{SEA_ORM_CLI_PLACEHOLDER_MODULE}.rs"),
            "// placeholder",
        )
        .unwrap();
        fs::write(format!("{path}/m1_create_shop_table.rs"), "// shop").unwrap();
        fs::write(format!("{path}/notes.txt"), "").unwrap();

        let mut unreadable = Vec::new();
        let folder = MigrationsFolder::read(&path, &mut unreadable);

        assert!(unreadable.is_empty());
        assert_eq!(
            folder,
            MigrationsFolder {
                lib: Some("// lib".to_string()),
                placeholder: true,
                errors: vec![errors.join("shop.rs")],
                files: vec![
                    "lib.rs".to_string(),
                    "m1_create_shop_table.rs".to_string(),
                    format!("{SEA_ORM_CLI_PLACEHOLDER_MODULE}.rs"),
                ],
            }
        );
    }

    #[test]
    fn a_folder_without_lib_has_none_and_notes_nothing() {
        let dir = TempDir::new();
        let path = plan_src(&dir, None);

        let mut unreadable = Vec::new();
        let folder = MigrationsFolder::read(&path, &mut unreadable);

        assert!(unreadable.is_empty());
        assert_eq!(folder, MigrationsFolder::default());
    }

    // A `lib.rs` that is there but can't be read (a directory by that name)
    // is noted, never taken for a missing one.
    #[test]
    fn a_lib_that_cannot_be_read_is_noted_not_taken_for_a_missing_one() {
        let dir = TempDir::new();
        let path = plan_src(&dir, None);
        fs::create_dir(lib_path(&path)).unwrap();

        let mut unreadable = Vec::new();
        let folder = MigrationsFolder::read(&path, &mut unreadable);

        assert_eq!(folder.lib, None);
        assert_eq!(unreadable.len(), 1);
        assert!(
            format!("{:#}", unreadable[0]).contains("lib.rs"),
            "{:#}",
            unreadable[0]
        );
    }
}
