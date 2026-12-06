use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Result;

use crate::{
    atomic::SourceItems,
    migration::{
        builder_data::read::collect_data::models::rust_files::rust_files, former_snapshot_dir,
        snapshot_file_path,
    },
};

/// The table snapshots of `snapshots/` itself, written before they had their
/// own folder, moved into `snapshots/tables/` with the batch: each one leaves
/// the former folder, and goes into `snapshots/tables/` as it was written
/// unless the batch writes it there already, or `snapshots/tables/` holds the
/// table (the read left the former one out). One the batch takes away
/// already is left to it. No migration.
pub(crate) fn moved_table_snapshots(
    migrations_path: &str,
    batch: &[(PathBuf, SourceItems)],
) -> Result<Vec<(PathBuf, SourceItems)>> {
    let former = former_snapshot_dir(migrations_path);
    if !Path::new(&former).is_dir() {
        return Ok(Vec::new());
    }
    let planned = |path: &Path| batch.iter().any(|(known, _)| known == path);
    let mut moves = Vec::new();
    for path in rust_files(Path::new(&former))? {
        if planned(&path) {
            continue;
        }
        let Some(table) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let moved = PathBuf::from(snapshot_file_path(migrations_path, table));
        if !moved.exists() && !planned(&moved) {
            moves.push((moved, SourceItems::Bytes(fs::read(&path)?)));
        }
        moves.push((path, SourceItems::Remove));
    }
    Ok(moves)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{atomic::tests::TempDir, migration::snapshot_dir};

    fn src(dir: &TempDir) -> String {
        dir.join("src").to_str().unwrap().to_string()
    }

    fn put(folder: &str, name: &str, content: &str) {
        fs::create_dir_all(folder).unwrap();
        fs::write(format!("{folder}/{name}"), content).unwrap();
    }

    fn former_file(path: &str, table: &str) -> PathBuf {
        PathBuf::from(format!("{}/{table}.rs", former_snapshot_dir(path)))
    }

    /// Each move as its path and what it does: the content it writes, or
    /// `<removed>`.
    fn shown(moves: &[(PathBuf, SourceItems)]) -> Vec<(PathBuf, String)> {
        moves
            .iter()
            .map(|(path, source)| {
                let what = match source {
                    SourceItems::Bytes(content) => String::from_utf8(content.clone()).unwrap(),
                    SourceItems::Remove => "<removed>".to_string(),
                    SourceItems::File(_) => "<file>".to_string(),
                };
                (path.clone(), what)
            })
            .collect()
    }

    fn written(path: &str, table: &str, content: &str) -> (PathBuf, String) {
        (
            PathBuf::from(snapshot_file_path(path, table)),
            content.to_string(),
        )
    }

    fn removed(path: PathBuf) -> (PathBuf, String) {
        (path, "<removed>".to_string())
    }

    // A project that never had the former folder has nothing to move.
    #[test]
    fn without_a_former_folder_nothing_moves() {
        let dir = TempDir::new();
        let path = src(&dir);
        fs::create_dir_all(&path).unwrap();

        assert!(moved_table_snapshots(&path, &[]).unwrap().is_empty());
    }

    // Each snapshot goes under `tables/` as it is, and leaves the former
    // folder, the copy first: by name, whatever order they were written in.
    // What is not a `.rs` file, and the folder of the tables itself, stay.
    #[test]
    fn each_snapshot_is_copied_into_tables_then_removed_by_name() {
        let dir = TempDir::new();
        let path = src(&dir);
        let former = former_snapshot_dir(&path);
        put(&former, "plats.rs", "// plats");
        put(&former, "menus.rs", "// menus");
        put(&former, "notes.md", "the developer's");
        put(&snapshot_dir(&path), "other.rs", "// other, in tables");

        let moves = moved_table_snapshots(&path, &[]).unwrap();

        assert_eq!(
            shown(&moves),
            [
                written(&path, "menus", "// menus"),
                removed(former_file(&path, "menus")),
                written(&path, "plats", "// plats"),
                removed(former_file(&path, "plats")),
            ]
        );
    }

    // `tables/` holds the table already: its snapshot is not touched, the
    // former one only goes. The other table of the former folder still moves.
    #[test]
    fn a_table_tables_holds_already_is_only_removed_from_the_former_folder() {
        let dir = TempDir::new();
        let path = src(&dir);
        let former = former_snapshot_dir(&path);
        put(&former, "menus.rs", "// former menus");
        put(&former, "plats.rs", "// plats");
        put(&snapshot_dir(&path), "menus.rs", "// menus");

        let moves = moved_table_snapshots(&path, &[]).unwrap();

        assert_eq!(
            shown(&moves),
            [
                removed(former_file(&path, "menus")),
                written(&path, "plats", "// plats"),
                removed(former_file(&path, "plats")),
            ]
        );
    }

    // The batch writes the table in `tables/` already (a snapshot written
    // from its model, or corrected): that one stays, the former one goes.
    #[test]
    fn a_table_the_batch_writes_in_tables_is_not_copied_over_it() {
        let dir = TempDir::new();
        let path = src(&dir);
        put(&former_snapshot_dir(&path), "menus.rs", "// former menus");
        let batch = [(
            PathBuf::from(snapshot_file_path(&path, "menus")),
            SourceItems::Bytes(b"// from the model".to_vec()),
        )];

        let moves = moved_table_snapshots(&path, &batch).unwrap();

        assert_eq!(shown(&moves), [removed(former_file(&path, "menus"))]);
    }

    // The batch takes the former snapshot away already (its table was
    // dropped): nothing more is done with it, and nothing is copied.
    #[test]
    fn a_former_snapshot_the_batch_takes_away_is_left_to_it() {
        let dir = TempDir::new();
        let path = src(&dir);
        let former = former_snapshot_dir(&path);
        put(&former, "menus.rs", "// menus");
        put(&former, "plats.rs", "// plats");
        let batch = [(former_file(&path, "menus"), SourceItems::Remove)];

        let moves = moved_table_snapshots(&path, &batch).unwrap();

        assert_eq!(
            shown(&moves),
            [
                written(&path, "plats", "// plats"),
                removed(former_file(&path, "plats")),
            ]
        );
    }

    // A path of the batch that is neither the former snapshot nor its place
    // in `tables/` changes nothing.
    #[test]
    fn what_the_batch_writes_elsewhere_changes_nothing() {
        let dir = TempDir::new();
        let path = src(&dir);
        put(&former_snapshot_dir(&path), "menus.rs", "// menus");
        let batch = [(
            PathBuf::from(snapshot_file_path(&path, "plats")),
            SourceItems::Bytes(b"// plats".to_vec()),
        )];

        let moves = moved_table_snapshots(&path, &batch).unwrap();

        assert_eq!(
            shown(&moves),
            [
                written(&path, "menus", "// menus"),
                removed(former_file(&path, "menus")),
            ]
        );
    }
}
