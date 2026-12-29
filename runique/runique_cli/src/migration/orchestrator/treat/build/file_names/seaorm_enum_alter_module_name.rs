use crate::migration::{data::enum_type::file_name, utils::module_name};

/// SeaORM module name for the migration that changes the values of the enum
/// `name` (`m{timestamp}_alter_{name}_enum`).
pub fn seaorm_enum_alter_module_name(timestamp: &str, name: &str) -> String {
    module_name(timestamp, "alter", &file_name(name), "enum")
}
