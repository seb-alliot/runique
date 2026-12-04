use super::seaorm_alter_module_name;
use crate::migration::utils::module_file_path;

/// Builds the file path of the SeaORM ALTER migration for `table`.
pub fn seaorm_alter_file_path(migrations_path: &str, timestamp: &str, table: &str) -> String {
    module_file_path(migrations_path, &seaorm_alter_module_name(timestamp, table))
}
