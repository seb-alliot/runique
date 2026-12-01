//! Every model against its snapshot.
use crate::migration::{builder_data::read::treat::adopt_lengths, data, *};
use anyhow::Result;

/// Computes the diff for every model, from what the read handed over:
/// `snapshots` are the snapshots of the models' tables, `without_lengths`
/// the tables whose snapshot doesn't record column lengths. Nothing is read,
/// nothing is written. A table of `renames` (former name, name) is compared
/// to the snapshot of its former name; what the renames explain is taken out
/// of every diff and kept in `Changes::renames`.
pub fn compute_main_changes(
    schemas: &[ParsedSchema],
    renames: &[(String, String)],
    snapshots: &[ParsedSchema],
    without_lengths: &[String],
) -> Result<Vec<Changes>> {
    let mut all_changes: Vec<Changes> = Vec::new();
    let mut changed_keys: Vec<String> = Vec::new();

    for schema in schemas {
        let snapshot_of = renames
            .iter()
            .find(|(_, new)| *new == schema.table_name)
            .map_or(&schema.table_name, |(old, _)| old);

        let changes = match snapshots.iter().find(|s| s.table_name == *snapshot_of) {
            Some(snapshot) => {
                let mut previous = snapshot.clone();
                // A snapshot that doesn't know its lengths takes the
                // model's: upgrading never produces a length migration on
                // its own.
                if without_lengths.contains(snapshot_of) {
                    adopt_lengths(&mut previous, schema);
                }

                changed_keys.extend(data::primary_key::find(&previous, schema));

                let followed = follow_renames(&mut previous, schema, renames);
                Changes {
                    renames: followed,
                    ..diff_schemas(&previous, schema)
                }
            }
            None => creation_of(schema),
        };
        if !changes.is_empty() {
            all_changes.push(changes);
        }
    }
    data::primary_key::check(&changed_keys)?;
    Ok(all_changes)
}
