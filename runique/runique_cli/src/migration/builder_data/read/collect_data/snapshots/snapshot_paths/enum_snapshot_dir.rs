/// Directory of the enum snapshots (`snapshots/enums/`): one file per enum,
/// beside the snapshots of the tables.
pub fn enum_snapshot_dir(migrations_path: &str) -> String {
    format!("{}/snapshots/enums", migrations_path)
}
