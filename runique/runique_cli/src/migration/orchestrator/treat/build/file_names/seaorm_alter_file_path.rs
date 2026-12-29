use crate::migration::{
    orchestrator::treat::build::seaorm_alter_module_name, utils::module_file_path,
};

/// Builds the file path of the SeaORM ALTER migration for `table`.
pub fn seaorm_alter_file_path(migrations_path: &str, timestamp: &str, table: &str) -> String {
    module_file_path(migrations_path, &seaorm_alter_module_name(timestamp, table))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_the_alter_module_of_the_table_under_the_migrations_folder() {
        assert_eq!(
            seaorm_alter_file_path("migration/src", "20260101_000000", "posts"),
            "migration/src/m20260101_000000_alter_posts_table.rs"
        );
        assert_eq!(
            seaorm_alter_file_path("migration/src", "20260101_000000", "posts"),
            format!(
                "migration/src/{}.rs",
                seaorm_alter_module_name("20260101_000000", "posts")
            )
        );
    }
}
