//! `migration down` 4.1: the files of the batch, in memory.
use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

use super::report::DownReport;
use crate::{
    atomic::SourceItems,
    master::Paths,
    migration::{
        builder_rollback::changed_from::put_back,
        down::{
            collect_data::{LeftInFiles, TakenBack},
            treat::{RolledBack, snapshot},
        },
        up::apply::prepare::{drop_unused_enum_snapshots, moved_table_snapshots},
        utils::{
            DOWN, error_files, errors_dir,
            lib_file::{lib_path, parse_lib_state, render_lib},
            module_file_path,
        },
    },
};

/// The files of the batch, and what is told once they are written.
pub(crate) struct Prepare {
    pub(super) batch: Vec<(PathBuf, SourceItems)>,
    pub(super) report: DownReport,
}

/// What follows the migrations `taken` back, the most recent first: the
/// snapshots as they were before them, their `changed_from` in the models,
/// their files gone, from `lib.rs` too.
pub(super) fn prepare(paths: &Paths, taken: Vec<TakenBack>) -> Result<Prepare> {
    let migrations = &paths.migrations;
    let mut report = DownReport::default();
    for migration in &taken {
        match migration.left {
            LeftInFiles::WrittenByHand if migration.applied => {
                report.kept.push(migration.module.clone());
            }
            LeftInFiles::WrittenByHand => {}
            LeftInFiles::ItsFileOnly | LeftInFiles::Snapshots { .. } => {
                report.undone.push(migration.module.clone());
            }
        }
    }

    let RolledBack { before, after } = snapshot(migrations, taken)?;
    let mut batch = after.files_since(&before, migrations);
    let models = put_back(&paths.entities, &after.names_before())?;
    report.left_out = models.left_out;
    batch.extend(
        models
            .files
            .into_iter()
            .map(|(path, content)| (path, SourceItems::Bytes(content.into_bytes()))),
    );
    batch.extend(without_modules(migrations, &report.undone)?);

    let moves = moved_table_snapshots(migrations, &batch)?;
    batch.extend(moves);
    drop_unused_enum_snapshots(migrations, &mut batch)?;
    batch.extend(error_files(&errors_dir(migrations, DOWN), &[], ""));
    Ok(Prepare { batch, report })
}

/// `lib.rs` without `modules`, and their files taken away.
fn without_modules(
    migrations_path: &str,
    modules: &[String],
) -> Result<Vec<(PathBuf, SourceItems)>> {
    if modules.is_empty() {
        return Ok(Vec::new());
    }
    let lib = lib_path(migrations_path);
    let source = fs::read_to_string(&lib).with_context(|| lib.clone())?;
    let mut state = parse_lib_state(&source);
    state.mods.retain(|name| !modules.contains(name));
    let entries: Vec<String> = modules
        .iter()
        .map(|name| format!("Box::new({name}::Migration)"))
        .collect();
    state.entries.retain(|entry| !entries.contains(entry));

    let mut files = vec![(
        PathBuf::from(lib),
        SourceItems::Bytes(render_lib(&state).into_bytes()),
    )];
    files.extend(
        modules
            .iter()
            .map(|name| module_file_path(migrations_path, name))
            .filter(|path| Path::new(path).exists())
            .map(|path| (path.into(), SourceItems::Remove)),
    );
    Ok(files)
}
