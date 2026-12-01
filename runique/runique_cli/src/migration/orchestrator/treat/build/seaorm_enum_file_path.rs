/// Builds the file path of a migration of an enum from its module name.
pub fn seaorm_enum_file_path(migrations_path: &str, module: &str) -> String {
    format!("{}/{}.rs", migrations_path, module)
}
