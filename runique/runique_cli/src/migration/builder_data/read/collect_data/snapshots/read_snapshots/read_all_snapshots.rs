use crate::{migration::builder_data::read::collect_data::snapshots::*, utils::Refusal};

/// Reads every snapshot of `snapshots/tables/`, of `snapshots/` itself (where
/// they were before, until `migration up` moves them) and of
/// `snapshots/runique/`: each `.rs` must parse and describe the table its
/// file is named after. Any other file is ignored. Returns the snapshots of
/// the tables, the ones Runique migrated for a model, each with what it
/// records; one of `snapshots/` whose table `snapshots/tables/` holds already
/// is left out. The `extend!{}` snapshots are checked, not returned. A
/// snapshot that can't be read or is not named after its table is noted in
/// `unreadable`, and the reading goes on.
pub(crate) fn read_all_snapshots(
    migrations_path: &str,
    unreadable: &mut Vec<anyhow::Error>,
) -> Vec<SnapshotRead> {
    let mut found: Vec<SnapshotRead> = Vec::new();
    for (dir, of_a_model) in [
        (snapshot_dir(migrations_path), true),
        (former_snapshot_dir(migrations_path), true),
        (extend_snapshot_dir(migrations_path), false),
    ] {
        if !Path::new(&dir).is_dir() {
            continue;
        }
        for path in read_rust_files(Path::new(&dir), unreadable) {
            let shown = path.display().to_string();
            let schema = match parse_create_file(&shown) {
                Ok(schema) => schema,
                Err(_) => {
                    unreadable.push(anyhow::Error::new(
                        Refusal::new(
                            runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_UNREADABLE,
                            [&shown],
                        )
                        .about_file(&shown),
                    ));
                    continue;
                }
            };
            let expected = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if schema.table_name != expected {
                unreadable.push(anyhow::Error::new(
                    Refusal::new(
                        runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_MISNAMED,
                        [shown.as_str(), schema.table_name.as_str()],
                    )
                    .about_table(&schema.table_name),
                ));
                continue;
            }
            if of_a_model
                && !found
                    .iter()
                    .any(|read| read.schema.table_name == schema.table_name)
            {
                match records_lengths(&shown) {
                    Ok(records_lengths) => found.push(SnapshotRead {
                        schema,
                        records_lengths,
                    }),
                    Err(reason) => unreadable.push(reason),
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::{
        atomic::tests::TempDir,
        migration::{ColumnType, types::ParsedColumn, up::apply::prepare::extend_snapshot_content},
    };

    const MENUS: &str =
        r#"model! { Menu, table: "menus", pk: id => i32, { title: text [required], } }"#;
    const MENUS_WIDER: &str = r#"model! { Menu, table: "menus", pk: id => i32, { title: text [required], body: text [required], } }"#;
    const PLATS: &str =
        r#"model! { Plat, table: "plats", pk: id => i32, { name: text [required], } }"#;

    fn snapshot_of(model: &str) -> String {
        generate_snapshot_file(&parse_model_from_source(model).unwrap().unwrap().schema)
    }

    /// Writes `content` as `name` in `folder` of `dir`'s `src/snapshots`.
    fn put(dir: &TempDir, folder: &str, name: &str, content: &str) {
        let folder = dir.join("src/snapshots").join(folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(name), content).unwrap();
    }

    fn src(dir: &TempDir) -> String {
        dir.join("src").to_str().unwrap().to_string()
    }

    fn columns_of(read: &[SnapshotRead], table: &str) -> Vec<String> {
        read.iter()
            .find(|found| found.schema.table_name == table)
            .unwrap()
            .schema
            .columns
            .iter()
            .map(|column| column.name.clone())
            .collect()
    }

    // The former folder is read as the folder of the tables is: a table
    // only it holds comes back, its lengths recorded as the file says.
    #[test]
    fn a_table_only_the_former_folder_holds_is_read() {
        let dir = TempDir::new();
        put(&dir, "", "menus.rs", &snapshot_of(MENUS));
        let mut unreadable = Vec::new();

        let read = read_all_snapshots(&src(&dir), &mut unreadable);

        assert!(unreadable.is_empty());
        assert_eq!(read.len(), 1);
        assert_eq!(read[0].schema.table_name, "menus");
        assert!(read[0].records_lengths);
    }

    // A table both folders hold is read once, from `tables/`: the former
    // snapshot, wider, is left out; a table only the former holds still
    // comes back, after the ones of `tables/`.
    #[test]
    fn a_table_tables_holds_already_is_not_read_again_from_the_former_folder() {
        let dir = TempDir::new();
        put(&dir, "tables", "menus.rs", &snapshot_of(MENUS));
        put(&dir, "", "menus.rs", &snapshot_of(MENUS_WIDER));
        put(&dir, "", "plats.rs", &snapshot_of(PLATS));
        let mut unreadable = Vec::new();

        let read = read_all_snapshots(&src(&dir), &mut unreadable);

        assert!(unreadable.is_empty());
        let tables: Vec<&str> = read
            .iter()
            .map(|found| found.schema.table_name.as_str())
            .collect();
        assert_eq!(tables, ["menus", "plats"]);
        assert_eq!(columns_of(&read, "menus"), ["title"]);
    }

    // The same table in both folders, the other way round: nothing of it
    // is read twice either, whichever folder holds the wider one.
    #[test]
    fn a_table_is_read_once_when_both_folders_hold_it() {
        let dir = TempDir::new();
        put(&dir, "tables", "menus.rs", &snapshot_of(MENUS_WIDER));
        put(&dir, "", "menus.rs", &snapshot_of(MENUS));
        let mut unreadable = Vec::new();

        let read = read_all_snapshots(&src(&dir), &mut unreadable);

        assert_eq!(read.len(), 1);
        assert_eq!(columns_of(&read, "menus"), ["title", "body"]);
    }

    // The snapshots of the extensions are checked, never returned, even when
    // no table of the same name was found before them.
    #[test]
    fn an_extension_snapshot_is_never_returned() {
        let dir = TempDir::new();
        let users = ParsedSchema {
            table_name: "eihwaz_users".into(),
            primary_key: Some(ParsedColumn {
                name: "id".into(),
                col_type: ColumnType::Integer,
                ..ParsedColumn::default()
            }),
            columns: vec![ParsedColumn {
                name: "bio".into(),
                col_type: ColumnType::String,
                max_length: Some(50),
                ..ParsedColumn::default()
            }],
            ..ParsedSchema::default()
        };
        let extension = extend_snapshot_content(&users);
        put(&dir, "runique", "eihwaz_users.rs", &extension);
        put(&dir, "tables", "menus.rs", &snapshot_of(MENUS));
        let mut unreadable = Vec::new();

        let read = read_all_snapshots(&src(&dir), &mut unreadable);

        assert!(unreadable.is_empty());
        assert_eq!(read.len(), 1);
        assert_eq!(read[0].schema.table_name, "menus");
    }

    // A snapshot of the former folder that can't be read or is named after
    // another table is noted like one of `tables/`, and the others are read.
    #[test]
    fn an_unreadable_snapshot_of_the_former_folder_is_noted() {
        let dir = TempDir::new();
        put(&dir, "", "broken.rs", "fn main() {}");
        put(&dir, "", "plats.rs", &snapshot_of(MENUS));
        put(&dir, "", "menus.rs", &snapshot_of(MENUS));
        let mut unreadable = Vec::new();

        let read = read_all_snapshots(&src(&dir), &mut unreadable);

        assert_eq!(unreadable.len(), 2);
        assert_eq!(read.len(), 1);
        assert_eq!(read[0].schema.table_name, "menus");
    }

    // The folder of the tables, inside the former one, is no snapshot of it,
    // and a former folder that doesn't exist is no error.
    #[test]
    fn the_folder_of_the_tables_is_not_read_as_a_file_of_the_former_one() {
        let dir = TempDir::new();
        put(&dir, "tables", "menus.rs", &snapshot_of(MENUS));
        let mut unreadable = Vec::new();

        let read = read_all_snapshots(&src(&dir), &mut unreadable);

        assert!(unreadable.is_empty());
        assert_eq!(read.len(), 1);
        assert!(read_all_snapshots(&src(&TempDir::new()), &mut unreadable).is_empty());
    }
}
