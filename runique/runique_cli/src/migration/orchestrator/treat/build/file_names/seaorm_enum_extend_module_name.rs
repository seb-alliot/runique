use crate::migration::{data::enum_type::file_name, utils::module_name};

/// SeaORM module name for the migration that adds values to the enum `name`
/// (`m{timestamp}_extend_{name}_enum`).
pub fn seaorm_enum_extend_module_name(timestamp: &str, name: &str) -> String {
    module_name(timestamp, "extend", &file_name(name), "enum")
}
