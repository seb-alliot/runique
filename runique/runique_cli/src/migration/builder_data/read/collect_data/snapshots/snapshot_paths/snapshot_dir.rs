/// `snapshots/tables/` directory (current table state, used only for diffing).
#[doc = include_str!("../../../../../../../doc-tests/migration/paths_snapshot_dir.md")]
pub fn snapshot_dir(migrations_path: &str) -> String {
    format!("{}/snapshots/tables", migrations_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "/project/migration/src";

    #[test]
    fn snapshot_dir_standard() {
        assert_eq!(
            snapshot_dir(BASE),
            "/project/migration/src/snapshots/tables"
        );
    }

    #[test]
    fn snapshot_dir_relative() {
        assert_eq!(snapshot_dir("migrations"), "migrations/snapshots/tables");
    }
}
