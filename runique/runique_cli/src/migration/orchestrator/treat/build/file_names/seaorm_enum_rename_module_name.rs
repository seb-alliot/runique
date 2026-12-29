use crate::migration::{data::enum_type::file_name, utils::module_name};

/// SeaORM module name for the migration that gives the enum the name `name`
/// (`m{timestamp}_rename_{name}_enum`).
pub fn seaorm_enum_rename_module_name(timestamp: &str, name: &str) -> String {
    module_name(timestamp, "rename", &file_name(name), "enum")
}
