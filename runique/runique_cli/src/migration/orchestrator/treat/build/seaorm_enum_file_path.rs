/// Builds the file path of a migration from its module name. First written
/// for the migrations of enums, it serves every file the list of the run
/// names.
pub fn seaorm_enum_file_path(migrations_path: &str, module: &str) -> String {
    format!("{}/{}.rs", migrations_path, module)
}
