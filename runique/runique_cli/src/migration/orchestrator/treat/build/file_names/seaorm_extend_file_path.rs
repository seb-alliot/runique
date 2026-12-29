use crate::migration::{
    orchestrator::treat::build::seaorm_extend_module_name, utils::module_file_path,
};

/// Builds the file path of the SeaORM `extend!{}` migration for `table`.
pub fn seaorm_extend_file_path(migrations_path: &str, timestamp: &str, table: &str) -> String {
    module_file_path(
        migrations_path,
        &seaorm_extend_module_name(timestamp, table),
    )
}
