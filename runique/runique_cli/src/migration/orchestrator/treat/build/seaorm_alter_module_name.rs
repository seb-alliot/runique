use crate::migration::utils::module_name;

/// Builds the SeaORM module name for an ALTER migration on `table` (`m{timestamp}_alter_{table}_table`).
pub fn seaorm_alter_module_name(timestamp: &str, table: &str) -> String {
    module_name(timestamp, "alter", table, "table")
}
