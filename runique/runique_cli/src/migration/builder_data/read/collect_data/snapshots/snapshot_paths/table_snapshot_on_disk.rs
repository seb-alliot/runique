use std::path::Path;

use crate::migration::builder_data::read::collect_data::snapshots::{
    former_snapshot_dir, snapshot_file_path,
};

/// Where the snapshot of `table` is on disk: in `snapshots/tables/`, or in
/// the former folder while `migration up` has not moved it there yet. A
/// table with neither gets its place in `snapshots/tables/`.
pub fn table_snapshot_on_disk(migrations_path: &str, table: &str) -> String {
    let current = snapshot_file_path(migrations_path, table);
    let former = format!("{}/{}.rs", former_snapshot_dir(migrations_path), table);
    if !Path::new(&current).exists() && Path::new(&former).exists() {
        return former;
    }
    current
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::{atomic::tests::TempDir, migration::snapshot_dir};

    #[test]
    fn the_former_folder_only_while_tables_has_none() {
        let dir = TempDir::new();
        let path = dir.path().to_str().unwrap();
        let current = snapshot_file_path(path, "menus");
        let former = format!("{}/menus.rs", former_snapshot_dir(path));
        assert_eq!(table_snapshot_on_disk(path, "menus"), current);

        fs::create_dir_all(former_snapshot_dir(path)).unwrap();
        fs::write(&former, "").unwrap();
        assert_eq!(table_snapshot_on_disk(path, "menus"), former);

        fs::create_dir_all(snapshot_dir(path)).unwrap();
        fs::write(&current, "").unwrap();
        assert_eq!(table_snapshot_on_disk(path, "menus"), current);
    }
}
