/// SeaORM module name for the migration that changes the values of the enum
/// `name` (`m{timestamp}_alter_{name}_enum`).
pub fn seaorm_enum_alter_module_name(timestamp: &str, name: &str) -> String {
    format!("m{}_alter_{}_enum", timestamp, name)
}
