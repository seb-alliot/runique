use super::*;
use crate::utils::Refusal;

/// Reads every snapshot of `snapshots/` and `snapshots/runique/`: each `.rs`
/// must parse and describe the table its file is named after. Any other file
/// is ignored. Returns the snapshots of `snapshots/` itself, the ones Runique
/// migrated for a model, each with what it records: the `extend!{}`
/// snapshots are checked, not returned. A snapshot that can't be read or is
/// not named after its table is noted in `unreadable`, and the reading goes
/// on.
pub(crate) fn read_all_snapshots(
    migrations_path: &str,
    unreadable: &mut Vec<anyhow::Error>,
) -> Vec<SnapshotRead> {
    let mut found = Vec::new();
    for (dir, of_a_model) in [
        (snapshot_dir(migrations_path), true),
        (extend_snapshot_dir(migrations_path), false),
    ] {
        if !Path::new(&dir).is_dir() {
            continue;
        }
        for path in read_rust_files(Path::new(&dir), unreadable) {
            let shown = path.display().to_string();
            let schema = match parse_create_file(&shown) {
                Ok(schema) => schema,
                Err(_) => {
                    unreadable.push(anyhow::Error::new(
                        Refusal::new(
                            runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_UNREADABLE,
                            [&shown],
                        )
                        .about_file(&shown),
                    ));
                    continue;
                }
            };
            let expected = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if schema.table_name != expected {
                unreadable.push(anyhow::Error::new(
                    Refusal::new(
                        runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_MISNAMED,
                        [shown.as_str(), schema.table_name.as_str()],
                    )
                    .about_table(&schema.table_name),
                ));
                continue;
            }
            if of_a_model {
                match records_lengths(&shown) {
                    Ok(records_lengths) => found.push(SnapshotRead {
                        schema,
                        records_lengths,
                    }),
                    Err(reason) => unreadable.push(reason),
                }
            }
        }
    }
    found
}
