//! What each migration to take back leaves in the files of the project.
use std::fs;

use anyhow::{Context, Result};

use crate::{
    migration::{
        builder_rollback::{
            changes::{SchemaChange, read_changes},
            snapshots::{UndoneChanges, undone_changes},
        },
        utils::{
            Direction, action_and_name,
            generated_modules::module_target::{ModuleTarget, module_target},
            migration_status::{MigrationFile, MigrationStatus},
            module_file_path,
        },
    },
    utils::Refusal,
};

/// A migration to take back.
#[derive(Debug)]
pub(in crate::migration::down) struct TakenBack {
    pub(in crate::migration::down) module: String,
    /// Whether the database holds it: its `down` is to run.
    pub(in crate::migration::down) applied: bool,
    pub(in crate::migration::down) left: LeftInFiles,
}

#[derive(Debug)]
pub(in crate::migration::down) enum LeftInFiles {
    /// Runique didn't write it: its file stays.
    WrittenByHand,
    /// The snapshots don't have its changes yet, and the models still have
    /// their `changed_from`: only its file goes.
    ItsFileOnly,
    /// The snapshots have its changes. `extended` is the table of its
    /// `extend!{}` block, when it is about one.
    Snapshots {
        changes: UndoneChanges,
        extended: Option<String>,
    },
}

/// Reads the migrations `files`, the most recent first. One whose changes
/// can't all be told is refused: the snapshots would no longer say what the
/// database holds.
pub(in crate::migration::down) fn taken_back(
    migrations_path: &str,
    files: &[MigrationFile],
) -> Result<Vec<TakenBack>> {
    files
        .iter()
        .map(|file| {
            let (applied, in_snapshots) = match file.status {
                MigrationStatus::Finished => (true, true),
                MigrationStatus::NotFinished => (true, false),
                MigrationStatus::NotAppliedHere => (false, true),
                MigrationStatus::NeverApplied | MigrationStatus::Unknown => (false, false),
            };
            let left = match module_target(&file.name) {
                None => LeftInFiles::WrittenByHand,
                Some(_) if !in_snapshots => LeftInFiles::ItsFileOnly,
                Some(target) => LeftInFiles::Snapshots {
                    changes: changes_of(migrations_path, &file.name, target)?,
                    extended: match target {
                        ModuleTarget::Extend(table) => Some(table.to_string()),
                        ModuleTarget::Table(_) | ModuleTarget::Enum(_) => None,
                    },
                },
            };
            Ok(TakenBack {
                module: file.name.clone(),
                applied,
                left,
            })
        })
        .collect()
}

fn changes_of(
    migrations_path: &str,
    module: &str,
    target: ModuleTarget<'_>,
) -> Result<UndoneChanges> {
    let path = module_file_path(migrations_path, module);
    let source = fs::read_to_string(&path).with_context(|| path.clone())?;
    let up = read_changes(&source, Direction::Up).with_context(|| path.clone())?;
    let mut down = read_changes(&source, Direction::Down).with_context(|| path.clone())?;

    let refused = |unknown: String| {
        Refusal::new(
            runique_i18n::keys::cli::migrate::error::DOWN_CHANGE_UNKNOWN,
            [path.clone(), unknown],
        )
    };
    let not_understood: Vec<String> = up
        .not_understood
        .into_iter()
        .chain(down.not_understood)
        .collect();
    if !not_understood.is_empty() {
        return Err(refused(not_understood.join(", ")).into());
    }
    // The migration of an enum an engine without enum types had nothing to
    // run for: only the one that creates it says enough by its name.
    if let ModuleTarget::Enum(name) = target
        && up.changes.is_empty()
        && down.changes.is_empty()
    {
        if !action_and_name(module, "enum").is_some_and(|action| action.starts_with("create_")) {
            return Err(refused(name.to_string()).into());
        }
        down.changes.push(SchemaChange::EnumDropped {
            name: name.to_string(),
        });
    }
    Ok(undone_changes(up.changes, down.changes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{atomic::tests::TempDir, migration::utils::migration_status::migration_files};

    // The file of an enum that has nothing to run: the one that creates it
    // says so by its name, any other is refused.
    #[test]
    fn an_enum_file_with_nothing_to_run_is_read_by_its_name_when_it_creates() {
        let dir = TempDir::new();
        let path = dir.path().to_str().unwrap();
        for (module, read) in [
            ("m20260101_000000_create_genre_enum", true),
            ("m20260101_000000_extend_genre_enum", false),
        ] {
            fs::write(module_file_path(path, module), "// Nothing to run.\n").unwrap();
            let taken = taken_back(
                path,
                &migration_files(&[(module, MigrationStatus::Finished)]),
            );
            match taken {
                Ok(taken) => {
                    assert!(read, "{module}");
                    assert!(matches!(taken[0].left, LeftInFiles::Snapshots { .. }));
                }
                Err(refused) => {
                    assert!(!read, "{module}: {refused:#}");
                    let refusal = refused.downcast_ref::<Refusal>().unwrap();
                    assert_eq!(refusal.args[1], "genre");
                }
            }
        }
    }
}
