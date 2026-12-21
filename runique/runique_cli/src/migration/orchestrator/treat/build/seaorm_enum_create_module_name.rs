use crate::migration::{data::enum_type::file_name, utils::module_name};

/// SeaORM module name for the migration that creates the enum `name`
/// (`m{timestamp}_create_{name}_enum`).
pub fn seaorm_enum_create_module_name(timestamp: &str, name: &str) -> String {
    module_name(timestamp, "create", &file_name(name), "enum")
}
