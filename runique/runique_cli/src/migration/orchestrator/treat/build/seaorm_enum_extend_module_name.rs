use crate::migration::utils::module_name;

/// SeaORM module name for the migration that adds values to the enum `name`
/// (`m{timestamp}_extend_{name}_enum`).
pub fn seaorm_enum_extend_module_name(timestamp: &str, name: &str) -> String {
    module_name(timestamp, "extend", name, "enum")
}
