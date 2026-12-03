use super::generate_enum_snapshot_file;
use crate::migration::{enum_snapshot_file_path, types::ParsedEnum};

/// The snapshots to write for the enums of `previous` that have none yet,
/// as (path, content): a project migrated before enums had snapshots gets
/// them once, with the values its tables were written with. No migration.
pub fn enum_snapshot_upgrades(
    previous: &[ParsedEnum],
    enum_snapshots: &[ParsedEnum],
    migrations_path: &str,
) -> Vec<(String, String)> {
    previous
        .iter()
        .filter(|known| {
            !enum_snapshots
                .iter()
                .any(|snapshot| snapshot.name == known.name)
        })
        .map(|known| {
            (
                enum_snapshot_file_path(migrations_path, &known.name),
                generate_enum_snapshot_file(known),
            )
        })
        .collect()
}
