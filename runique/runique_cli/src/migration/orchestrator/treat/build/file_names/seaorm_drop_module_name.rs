use crate::migration::utils::module_name;

/// SeaORM module name for the migration that drops `table`
/// (`m{timestamp}_drop_{table}_table`).
pub fn seaorm_drop_module_name(timestamp: &str, table: &str) -> String {
    module_name(timestamp, "drop", table, "table")
}
