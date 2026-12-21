use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::{
    atomic::SourceItems,
    migration::{
        ParsedSchema, builder_data::read::collect_data::snapshots as snapshot,
        enum_snapshot_file_path, enums_of_schemas, extend_snapshot_file_path, read_enum_snapshots,
        table_snapshot_on_disk,
    },
};

/// The snapshot of an enum no table uses any more goes with the batch: its
/// type went with the last column that used it, and the same enum declared
/// again later is a new one. Computed in memory, on the snapshots as `batch`
/// leaves them: the ones on disk, each replaced by what the batch writes or
/// takes away. A project without any enum snapshot has nothing to look for:
/// its other snapshots are not read.
pub(crate) fn drop_unused_enum_snapshots(
    migrations_path: &str,
    batch: &mut Vec<(PathBuf, SourceItems)>,
) -> Result<()> {
    let written = |folder: &str| -> Vec<(PathBuf, String)> {
        batch
            .iter()
            .filter_map(|(path, source)| match source {
                SourceItems::Bytes(content) if path.parent() == Some(Path::new(folder)) => {
                    Some((path.clone(), String::from_utf8_lossy(content).into_owned()))
                }
                SourceItems::Bytes(_) | SourceItems::File(_) | SourceItems::Remove => None,
            })
            .collect()
    };

    // The enums that have a snapshot once the batch is written: (its file,
    // whether the file is on disk already).
    let mut recorded: Vec<(PathBuf, bool)> = read_enum_snapshots(migrations_path)?
        .into_iter()
        .map(|found| {
            let path = enum_snapshot_file_path(migrations_path, &found.name);
            (PathBuf::from(path), true)
        })
        .collect();
    for (path, _) in written(&snapshot::enum_snapshot_dir(migrations_path)) {
        if !recorded.iter().any(|(known, _)| *known == path) {
            recorded.push((path, false));
        }
    }
    if recorded.is_empty() {
        return Ok(());
    }

    // The tables and the extensions, as their snapshots will be.
    let mut tables: Vec<ParsedSchema> = Vec::new();
    let of_models: Vec<(String, ParsedSchema)> = snapshot::read_all(migrations_path)?
        .into_iter()
        .map(|schema| {
            (
                table_snapshot_on_disk(migrations_path, &schema.table_name),
                schema,
            )
        })
        .collect();
    let of_extensions: Vec<(String, ParsedSchema)> = snapshot::read_extend(migrations_path)?
        .into_iter()
        .map(|schema| {
            (
                extend_snapshot_file_path(migrations_path, &schema.table_name),
                schema,
            )
        })
        .collect();
    for (folder, on_disk) in [
        (snapshot::snapshot_dir(migrations_path), of_models),
        (
            snapshot::extend_snapshot_dir(migrations_path),
            of_extensions,
        ),
    ] {
        tables.extend(
            on_disk
                .into_iter()
                .filter(|(path, _)| !batch.iter().any(|(planned, _)| planned == Path::new(path)))
                .map(|(_, schema)| schema),
        );
        for (_, content) in written(&folder) {
            tables
                .push(crate::migration::builder_data::read::treat::parse_seaorm_source(&content)?);
        }
    }
    let used = enums_of_schemas(&tables);

    for (path, on_disk) in recorded {
        // By file: an enum whose name only changes its case keeps the same one.
        if used
            .iter()
            .any(|known| Path::new(&enum_snapshot_file_path(migrations_path, &known.name)) == path)
        {
            continue;
        }
        batch.retain(|(planned, _)| *planned != path);
        if on_disk {
            batch.push((path, SourceItems::Remove));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::{
        atomic::tests::TempDir,
        migration::{
            ParsedEnum, generate_enum_snapshot_file, generate_snapshot_file,
            parse_model_from_source, snapshot_file_path,
        },
    };

    const BOOKS: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman] }, { genre: choice [enum(Genre), required] } }"#;
    const NOTES: &str =
        r#"model! { Note, table: "notes", pk: id => i32, { title: text [required] } }"#;

    fn table_snapshot(path: &str, table: &str, model: &str) -> (PathBuf, SourceItems) {
        let schema = parse_model_from_source(model).unwrap().unwrap().schema;
        (
            PathBuf::from(snapshot_file_path(path, table)),
            SourceItems::Bytes(generate_snapshot_file(&schema).into_bytes()),
        )
    }

    fn enum_snapshot(path: &str, name: &str) -> (PathBuf, SourceItems) {
        let found = ParsedEnum {
            name: name.to_string(),
            values: vec!["Roman".to_string()],
            places: Vec::new(),
            changes: Vec::new(),
        };
        (
            PathBuf::from(enum_snapshot_file_path(path, name)),
            SourceItems::Bytes(generate_enum_snapshot_file(&found).into_bytes()),
        )
    }

    fn paths(batch: &[(PathBuf, SourceItems)]) -> Vec<&Path> {
        batch.iter().map(|(path, _)| path.as_path()).collect()
    }

    // Everything is read from the batch, by the folder a file is in: the
    // snapshot of an enum the batch writes counts as recorded, the snapshot
    // of a table it writes counts as using its enums, and neither is taken
    // for the other.
    #[test]
    fn the_enum_a_table_of_the_batch_uses_keeps_its_snapshot() {
        let dir = TempDir::new();
        let path = dir.join("src").to_str().unwrap().to_string();
        fs::create_dir_all(&path).unwrap();
        let mut batch = vec![
            table_snapshot(&path, "books", BOOKS),
            enum_snapshot(&path, "genre"),
        ];

        drop_unused_enum_snapshots(&path, &mut batch).unwrap();

        assert_eq!(
            paths(&batch),
            [
                Path::new(&snapshot_file_path(&path, "books")),
                Path::new(&enum_snapshot_file_path(&path, "genre")),
            ]
        );
    }

    // The other side: the table the batch writes holds no enum, the
    // snapshot of the enum the batch writes goes, and the rest stays. It was
    // never on disk, so nothing is taken away.
    #[test]
    fn the_enum_no_table_of_the_batch_uses_loses_its_snapshot() {
        let dir = TempDir::new();
        let path = dir.join("src").to_str().unwrap().to_string();
        fs::create_dir_all(&path).unwrap();
        let mut batch = vec![
            table_snapshot(&path, "notes", NOTES),
            enum_snapshot(&path, "genre"),
        ];

        drop_unused_enum_snapshots(&path, &mut batch).unwrap();

        assert_eq!(
            paths(&batch),
            [Path::new(&snapshot_file_path(&path, "notes"))]
        );
    }

    /// The snapshot of `books` still in the former folder, and the one of
    /// its enum on disk.
    fn books_in_the_former_folder(path: &str) {
        let schema = parse_model_from_source(BOOKS).unwrap().unwrap().schema;
        let former = crate::migration::former_snapshot_dir(path);
        fs::create_dir_all(&former).unwrap();
        fs::write(
            format!("{former}/books.rs"),
            generate_snapshot_file(&schema),
        )
        .unwrap();
        let (enum_path, SourceItems::Bytes(content)) = enum_snapshot(path, "genre") else {
            unreachable!("an enum snapshot is written from memory")
        };
        fs::create_dir_all(enum_path.parent().unwrap()).unwrap();
        fs::write(enum_path, content).unwrap();
    }

    // A table still in the former folder uses its enums as one of `tables/`
    // does: the enum it holds keeps its snapshot.
    #[test]
    fn a_table_of_the_former_folder_keeps_the_snapshot_of_its_enum() {
        let dir = TempDir::new();
        let path = dir.join("src").to_str().unwrap().to_string();
        books_in_the_former_folder(&path);
        let mut batch = Vec::new();

        drop_unused_enum_snapshots(&path, &mut batch).unwrap();

        assert!(batch.is_empty());
    }

    // The batch takes that snapshot away (its table is dropped): it is found
    // where it is, so the enum goes with it, and the file of the enum is
    // taken away.
    #[test]
    fn the_enum_of_a_former_snapshot_the_batch_takes_away_loses_its_snapshot() {
        let dir = TempDir::new();
        let path = dir.join("src").to_str().unwrap().to_string();
        books_in_the_former_folder(&path);
        let mut batch = vec![(
            PathBuf::from(format!(
                "{}/books.rs",
                crate::migration::former_snapshot_dir(&path)
            )),
            SourceItems::Remove,
        )];

        drop_unused_enum_snapshots(&path, &mut batch).unwrap();

        assert_eq!(batch.len(), 2);
        assert_eq!(
            batch[1].0,
            PathBuf::from(enum_snapshot_file_path(&path, "genre"))
        );
        assert!(matches!(batch[1].1, SourceItems::Remove));
    }
}
