/// Directory the table snapshots were written in before they had their own
/// (`snapshots/`, now `snapshots/tables/`): read until `migration up` moves
/// them.
pub fn former_snapshot_dir(migrations_path: &str) -> String {
    format!("{}/snapshots", migrations_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{snapshot_dir, snapshot_file_path};

    #[test]
    fn the_former_folder_holds_the_folder_of_the_tables() {
        assert_eq!(former_snapshot_dir("migrations"), "migrations/snapshots");
        assert!(snapshot_dir("migrations").starts_with(&former_snapshot_dir("migrations")));
        assert_ne!(
            snapshot_file_path("migrations", "posts"),
            "migrations/snapshots/posts.rs"
        );
    }
}
