use crate::migration::{data::enum_type::file_name, utils::module_name};

/// SeaORM module name for the migration that drops the enum `name`
/// (`m{timestamp}_drop_{name}_enum`).
pub fn seaorm_enum_drop_module_name(timestamp: &str, name: &str) -> String {
    module_name(timestamp, "drop", &file_name(name), "enum")
}
