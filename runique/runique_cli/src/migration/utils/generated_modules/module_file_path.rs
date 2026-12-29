/// The file of the migration module `module`, under `migrations_path`.
pub fn module_file_path(migrations_path: &str, module: &str) -> String {
    format!("{migrations_path}/{module}.rs")
}
