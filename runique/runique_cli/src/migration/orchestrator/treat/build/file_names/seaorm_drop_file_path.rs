use crate::migration::{
    orchestrator::treat::build::seaorm_drop_module_name, utils::module_file_path,
};

/// Builds the file path of the SeaORM migration that drops `table`.
pub fn seaorm_drop_file_path(migrations_path: &str, timestamp: &str, table: &str) -> String {
    module_file_path(migrations_path, &seaorm_drop_module_name(timestamp, table))
}
