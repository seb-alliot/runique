use crate::migration::utils::module_name;

/// Builds the SeaORM module name for the migration that gives a table the name `table` (`m{timestamp}_rename_{table}_table`).
pub fn seaorm_rename_module_name(timestamp: &str, table: &str) -> String {
    module_name(timestamp, "rename", table, "table")
}
