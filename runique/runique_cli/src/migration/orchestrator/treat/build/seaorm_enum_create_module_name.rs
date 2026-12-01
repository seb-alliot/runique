/// SeaORM module name for the migration that creates the enum `name`
/// (`m{timestamp}_create_{name}_enum`).
pub fn seaorm_enum_create_module_name(timestamp: &str, name: &str) -> String {
    format!("m{}_create_{}_enum", timestamp, name)
}
