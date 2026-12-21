use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Result;

use super::{
    Prepare, drop_unused_enum_snapshots, enum_snapshot_upgrades, extend_snapshot_content,
    moved_table_snapshots, snapshot_upgrades, tables_following_their_enums, without_lengths,
};
use crate::{
    atomic::SourceItems,
    migration::{
        ParsedEnum, ParsedSchema, WAIT_MIGRATION,
        builder_data::read::collect_data::snapshots as snapshot,
        data::enum_type::file_name,
        dropped_table, enum_snapshot_file_path, enum_target, enums_of_schemas,
        extend_snapshot_file_path, generate_enum_snapshot_file, generate_snapshot_file, has_marker,
        merge_extend_schemas, migration_target, previous_enums, read_enum_snapshots, renamed_table,
        scan_entities, scan_extend_blocks, snapshot_file_path, table_snapshot_on_disk,
        up::apply::{applied_renames::cleared_files, record_applied::Recorded},
        utils::{UP, error_files, errors_dir},
        without_marker,
    },
};

/// `migration up` 4.1: the files of the batch, in memory. After a run that
/// succeeded, in one batch: every migration of `to_finish`
/// (the ones the database applied whose files are not finished) loses its
/// tag, and the table it changed gets its snapshot written from its model.
/// A migration that still waits for the database keeps its tag. A model no
/// applied migration concerns is left without one: its table isn't created
/// yet. An enum is recorded the same way: the migration that created it or
/// changed its values, applied, gets its snapshot written from the models.
///
/// In the same batch, whether a migration is finished or not: a snapshot
/// written before column lengths were recorded is written again from its
/// model, and an enum known only from the snapshots of its tables gets its
/// own snapshot, with the values the database has (Sébastien, 2026-12-03).
/// The table snapshots still in the former folder (`snapshots/` itself) move
/// into `snapshots/tables/` with the batch: until then, each is read where it
/// is (`table_snapshot_on_disk`).
pub(crate) fn prepare(
    entities_path: &str,
    migrations_path: &str,
    to_finish: &[String],
) -> Result<Prepare> {
    let mut finished: Vec<String> = Vec::new();
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    let mut targets: Vec<(bool, String)> = Vec::new();
    let mut enum_targets: Vec<String> = Vec::new();
    // Tables an applied migration dropped, and former names of the ones it
    // renamed: their snapshot goes. The last migration about a name decides:
    // a table may take the name another one left.
    let mut gone: Vec<String> = Vec::new();
    for module in to_finish {
        let path = Path::new(migrations_path).join(format!("{module}.rs"));
        if let Ok(content) = fs::read_to_string(&path)
            && has_marker(&content, WAIT_MIGRATION)
        {
            // A table renamed by this migration: the snapshot of its
            // former name goes, the new one is written below.
            if let Some(old) = renamed_table(&content) {
                targets.retain(|(extend, table)| *extend || table != old);
                gone.push(old.to_string());
            }
            files.push((path, without_marker(&content, WAIT_MIGRATION)));
            finished.push(module.clone());

            if let Some(table) = dropped_table(module) {
                targets.retain(|(extend, known)| *extend || known != table);
                gone.push(table.to_string());
            } else if let Some((extend, table)) = migration_target(module) {
                if !extend {
                    gone.retain(|name| name != table);
                }
                if !targets.iter().any(|(e, t)| *e == extend && t == table) {
                    targets.push((extend, table.to_string()));
                }
            } else if let Some(name) = enum_target(module)
                && !enum_targets.iter().any(|known| known == name)
            {
                enum_targets.push(name.to_string());
            }
        }
    }
    // The snapshots of the tables and of the extensions as they are on disk,
    // and those of them written before column lengths were recorded.
    let tables_on_disk = snapshot::read_all(migrations_path)?;
    let extensions_on_disk = snapshot::read_extend(migrations_path)?;
    let old_tables = without_lengths(&tables_on_disk, |table| {
        table_snapshot_on_disk(migrations_path, table)
    })?;
    let old_extensions = without_lengths(&extensions_on_disk, |table| {
        extend_snapshot_file_path(migrations_path, table)
    })?;

    // The models are only read when a snapshot is to be written from them: a
    // run that drops the last tables of a project has none left to read.
    let (models, extends) = if targets.is_empty()
        && enum_targets.is_empty()
        && old_tables.is_empty()
        && old_extensions.is_empty()
    {
        (Vec::new(), Vec::new())
    } else {
        (
            scan_entities(entities_path)?,
            merge_extend_schemas(scan_extend_blocks(entities_path)?),
        )
    };
    // The renames just applied are over: their `changed_from` leaves the
    // entity files, in the same batch as the snapshots that record them.
    if !targets.is_empty() || !enum_targets.is_empty() {
        files.extend(cleared_files(entities_path, &targets, &enum_targets)?);
    }
    // The tables whose snapshot this batch writes from their model.
    let rewritten: Vec<String> = targets.iter().map(|(_, table)| table.clone()).collect();
    // Extensions whose block is gone or has no field left: their snapshot goes.
    let mut emptied: Vec<PathBuf> = Vec::new();
    for (extend, table) in targets {
        if extend {
            let snapshot = PathBuf::from(extend_snapshot_file_path(migrations_path, &table));
            match extends.iter().find(|s| s.table_name == table) {
                Some(schema) if !schema.columns.is_empty() => {
                    files.push((snapshot, extend_snapshot_content(schema)));
                }
                _ => emptied.push(snapshot),
            }
        } else if let Some(schema) = models.iter().find(|s| s.table_name == table) {
            files.push((
                snapshot_file_path(migrations_path, &table).into(),
                generate_snapshot_file(schema),
            ));
        }
    }

    // The enums the applied migrations created or changed, as the models
    // declare them now. One no model declares any more has no snapshot to
    // write: it goes below, with the last column that used it.
    if !enum_targets.is_empty() {
        let declared: Vec<ParsedSchema> = models.iter().chain(&extends).cloned().collect();
        let applied: Vec<ParsedEnum> = enums_of_schemas(&declared)
            .into_iter()
            .filter(|found| enum_targets.contains(&file_name(&found.name)))
            .collect();
        for found in &applied {
            files.push((
                enum_snapshot_file_path(migrations_path, &found.name).into(),
                generate_enum_snapshot_file(found),
            ));
        }
        files.extend(tables_following_their_enums(
            migrations_path,
            &applied,
            &declared,
            &rewritten,
            &gone,
        )?);
    }

    let mut batch: Vec<(PathBuf, SourceItems)> = files
        .into_iter()
        .map(|(path, content)| (path, SourceItems::Bytes(content.into_bytes())))
        .collect();
    gone.sort();
    gone.dedup();
    for table in gone {
        let snapshot = PathBuf::from(table_snapshot_on_disk(migrations_path, &table));
        // Already gone (removed by hand): nothing to take away.
        if snapshot.exists() {
            batch.push((snapshot, SourceItems::Remove));
        }
    }
    for snapshot in emptied {
        if snapshot.exists() {
            batch.push((snapshot, SourceItems::Remove));
        }
    }
    // The snapshots of a former format, and the snapshots of the enums the
    // project has none of yet, that the batch doesn't already write.
    let taken: Vec<PathBuf> = batch.iter().map(|(path, _)| path.clone()).collect();
    let mut upgrades = snapshot_upgrades(
        migrations_path,
        &models,
        &extends,
        &old_tables,
        &old_extensions,
        &taken,
    );
    let tables_before: Vec<ParsedSchema> = tables_on_disk
        .into_iter()
        .chain(extensions_on_disk)
        .collect();
    let enum_snapshots = read_enum_snapshots(migrations_path)?;
    upgrades.extend(
        enum_snapshot_upgrades(
            &previous_enums(&tables_before, &enum_snapshots),
            &enum_snapshots,
            migrations_path,
        )
        .into_iter()
        .map(|(path, content)| (PathBuf::from(path), content))
        .filter(|(path, _)| !taken.contains(path)),
    );
    let upgraded: Vec<PathBuf> = upgrades.iter().map(|(path, _)| path.clone()).collect();
    batch.extend(
        upgrades
            .into_iter()
            .map(|(path, content)| (path, SourceItems::Bytes(content.into_bytes()))),
    );

    let moves = moved_table_snapshots(migrations_path, &batch)?;
    batch.extend(moves);
    drop_unused_enum_snapshots(migrations_path, &mut batch)?;
    // An enum snapshot the batch no longer writes is no upgrade.
    let upgraded = upgraded
        .iter()
        .filter(|path| batch.iter().any(|(planned, _)| planned == *path))
        .count();
    // A run that comes this far stopped on no error: what a refused run
    // left in `errors/up/` goes with the batch.
    batch.extend(error_files(&errors_dir(migrations_path, UP), &[], ""));
    Ok(Prepare {
        batch,
        recorded: Recorded { finished, upgraded },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        atomic::tests::TempDir,
        migration::{generate_snapshot_file, parse_model_from_source},
    };

    const BOOKS: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman] }, { genre: choice [enum(Genre), required] } }"#;
    const DROP_BOOKS: &str = "m20260101_000000_drop_books_table";

    /// A migrations folder whose only snapshot is the one of `books`, an
    /// enum nothing records yet: the enum gets a snapshot of its own, an
    /// upgrade.
    fn books_without_enum_snapshot(dir: &TempDir) -> String {
        let path = dir.join("src").to_str().unwrap().to_string();
        let schema = parse_model_from_source(BOOKS).unwrap().unwrap().schema;
        fs::create_dir_all(format!("{path}/snapshots/tables")).unwrap();
        fs::write(
            snapshot_file_path(&path, "books"),
            generate_snapshot_file(&schema),
        )
        .unwrap();
        path
    }

    // An upgrade the batch writes is counted, once.
    #[test]
    fn an_enum_snapshot_the_batch_writes_is_counted_as_an_upgrade() {
        let dir = TempDir::new();
        let path = books_without_enum_snapshot(&dir);

        let prepared = prepare(&path, &path, &[]).unwrap();

        assert_eq!(
            prepared
                .batch
                .iter()
                .map(|(path, _)| path.clone())
                .collect::<Vec<_>>(),
            [PathBuf::from(enum_snapshot_file_path(&path, "genre"))]
        );
        assert_eq!(prepared.recorded.upgraded, 1);
    }

    // An upgrade the batch ends up not writing is not counted, whatever else
    // the batch holds: the last column that used the enum went with its
    // table, and the enum with it.
    #[test]
    fn an_upgrade_the_batch_drops_again_is_not_counted() {
        let dir = TempDir::new();
        let path = books_without_enum_snapshot(&dir);
        fs::write(
            format!("{path}/{DROP_BOOKS}.rs"),
            format!("{WAIT_MIGRATION}\n// drops books\n"),
        )
        .unwrap();

        let prepared = prepare(&path, &path, &[DROP_BOOKS.to_string()]).unwrap();

        assert_eq!(prepared.recorded.finished, [DROP_BOOKS]);
        assert!(
            prepared
                .batch
                .iter()
                .all(|(planned, _)| *planned != Path::new(&enum_snapshot_file_path(&path, "genre"))),
            "the enum snapshot is not written"
        );
        assert!(
            prepared.batch.iter().any(|(planned, source)| {
                *planned == Path::new(&snapshot_file_path(&path, "books"))
                    && matches!(source, SourceItems::Remove)
            }),
            "the snapshot of the dropped table goes"
        );
        assert_eq!(prepared.recorded.upgraded, 0);
    }

    const NOTES: &str =
        r#"model! { Note, table: "notes", pk: id => i32, { title: text [required] } }"#;

    // A snapshot of the former folder written before lengths were recorded:
    // it is found where it is (the former folder), written again from its
    // model in `tables/`, counted as an upgrade, and the former file goes.
    #[test]
    fn a_former_snapshot_without_lengths_is_written_again_in_tables() {
        let dir = TempDir::new();
        let path = dir.join("src").to_str().unwrap().to_string();
        let entities = dir.join("entities");
        fs::create_dir_all(&entities).unwrap();
        fs::write(entities.join("note.rs"), NOTES).unwrap();
        let schema = parse_model_from_source(NOTES).unwrap().unwrap().schema;
        let written = generate_snapshot_file(&schema);
        let former = format!("{}/notes.rs", crate::migration::former_snapshot_dir(&path));
        fs::create_dir_all(Path::new(&former).parent().unwrap()).unwrap();
        fs::write(
            &former,
            without_marker(&written, super::super::SNAPSHOT_LENGTHS_MARKER),
        )
        .unwrap();

        let prepared = prepare(entities.to_str().unwrap(), &path, &[]).unwrap();

        let batch: Vec<(PathBuf, String)> = prepared
            .batch
            .iter()
            .map(|(planned, source)| {
                let what = match source {
                    SourceItems::Bytes(content) => String::from_utf8(content.clone()).unwrap(),
                    SourceItems::Remove => "<removed>".to_string(),
                    SourceItems::File(_) => "<file>".to_string(),
                };
                (planned.clone(), what)
            })
            .collect();
        assert_eq!(
            batch,
            [
                (PathBuf::from(snapshot_file_path(&path, "notes")), written),
                (PathBuf::from(&former), "<removed>".to_string()),
            ]
        );
        assert_eq!(prepared.recorded.upgraded, 1);
    }

    // The same snapshot, which records its lengths: nothing is written
    // again, it only moves, as it is.
    #[test]
    fn a_former_snapshot_with_lengths_only_moves() {
        let dir = TempDir::new();
        let path = dir.join("src").to_str().unwrap().to_string();
        let entities = dir.join("entities");
        fs::create_dir_all(&entities).unwrap();
        fs::write(entities.join("note.rs"), NOTES).unwrap();
        let schema = parse_model_from_source(NOTES).unwrap().unwrap().schema;
        let written = generate_snapshot_file(&schema);
        let former = format!("{}/notes.rs", crate::migration::former_snapshot_dir(&path));
        fs::create_dir_all(Path::new(&former).parent().unwrap()).unwrap();
        fs::write(&former, &written).unwrap();

        let prepared = prepare(entities.to_str().unwrap(), &path, &[]).unwrap();

        assert_eq!(prepared.recorded.upgraded, 0);
        assert_eq!(prepared.batch.len(), 2);
        assert_eq!(
            prepared.batch[0].0,
            PathBuf::from(snapshot_file_path(&path, "notes"))
        );
        assert!(
            matches!(&prepared.batch[0].1, SourceItems::Bytes(content) if *content == written.as_bytes()),
        );
        assert_eq!(prepared.batch[1].0, PathBuf::from(&former));
        assert!(matches!(prepared.batch[1].1, SourceItems::Remove));
    }
}
