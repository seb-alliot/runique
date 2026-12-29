/// Path to the snapshot file of a table
#[doc = include_str!("../../../../../../../doc-tests/migration/paths_snapshot_file.md")]
pub fn snapshot_file_path(migrations_path: &str, table_name: &str) -> String {
    format!("{}/snapshots/tables/{}.rs", migrations_path, table_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::snapshot_dir;

    const BASE: &str = "/project/migration/src";
    const TABLE: &str = "eihwaz_users";

    #[test]
    fn snapshot_file_path_standard() {
        assert_eq!(
            snapshot_file_path(BASE, TABLE),
            "/project/migration/src/snapshots/tables/eihwaz_users.rs"
        );
    }

    #[test]
    fn snapshot_file_path_simple_table() {
        assert_eq!(
            snapshot_file_path("migrations", "posts"),
            "migrations/snapshots/tables/posts.rs"
        );
    }

    #[test]
    fn snapshot_is_inside_snapshot_dir() {
        let dir = snapshot_dir(BASE);
        let file = snapshot_file_path(BASE, TABLE);
        assert!(file.starts_with(&dir));
    }
}
