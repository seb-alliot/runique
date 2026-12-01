//! Length limit of the generated names (FK constraints, indexes) per engine.
use crate::migration::types::Changes;
use runique_i18n::{keys::cli::makemigrations::error, tf};

/// Scans a set of changes for FK constraint / index names that would exceed
/// MySQL's 64-character identifier limit (63 used here as the shared safe bound —
/// Postgres's own NAMEDATALEN-1 limit is one byte tighter). Checked once, upfront, over
/// the whole plan — before any migration file is generated — so the string-building
/// generators (`migration/generate/`) and the DSL-to-schema conversion (`to_schema.rs`) stay
/// pure and infallible. There is no `--force` escape hatch here, unlike
/// `check_destructive`: Runique won't guess a shortened name for you (that would make it
/// unpredictable from the `model!{}` declaration alone), so a human has to rename
/// something regardless.
pub fn collect_long_identifier_messages(all_changes: &[Changes]) -> Vec<String> {
    const MAX_LEN: usize = 63;
    let mut messages = Vec::new();

    for change in all_changes {
        for fk in change.added_fks.iter().chain(change.dropped_fks.iter()) {
            let name = format!(
                "{}_{}_{}_fkey",
                change.table_name, fk.from_column, fk.to_table
            );
            if name.len() > MAX_LEN {
                messages.push(tf(
                    error::KEY_NAME_TOO_LONG,
                    &[
                        name.clone(),
                        name.len().to_string(),
                        MAX_LEN.to_string(),
                        fk.from_column.clone(),
                    ],
                ));
            }
        }
        for key in &change.renames.keys {
            let name = format!(
                "{}_{}_{}_fkey",
                change.table_name, key.key.from_column, key.key.to_table
            );
            if name.len() > MAX_LEN {
                messages.push(tf(
                    error::KEY_NAME_TOO_LONG,
                    &[
                        name.clone(),
                        name.len().to_string(),
                        MAX_LEN.to_string(),
                        key.key.from_column.clone(),
                    ],
                ));
            }
        }
        for idx in change
            .added_indexes
            .iter()
            .chain(change.dropped_indexes.iter())
            .chain(change.renames.indexes.iter().map(|(_, new)| new))
        {
            if idx.name.len() > MAX_LEN {
                messages.push(tf(
                    error::INDEX_NAME_TOO_LONG,
                    &[
                        idx.name.clone(),
                        idx.name.len().to_string(),
                        MAX_LEN.to_string(),
                    ],
                ));
            }
        }
    }
    messages
}
