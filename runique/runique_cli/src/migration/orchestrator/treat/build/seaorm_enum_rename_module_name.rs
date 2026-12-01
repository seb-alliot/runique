/// SeaORM module name for the migration that gives the enum the name `name`
/// (`m{timestamp}_rename_{name}_enum`).
pub fn seaorm_enum_rename_module_name(timestamp: &str, name: &str) -> String {
    format!("m{}_rename_{}_enum", timestamp, name)
}
