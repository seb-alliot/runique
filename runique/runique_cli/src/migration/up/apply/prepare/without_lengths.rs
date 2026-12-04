use anyhow::Result;

use crate::migration::{ParsedSchema, builder_data::read::collect_data::snapshots as snapshot};

/// The tables of `snapshots` whose file, at `path_of(table)`, was written
/// before column lengths were recorded.
pub(crate) fn without_lengths(
    snapshots: &[ParsedSchema],
    path_of: impl Fn(&str) -> String,
) -> Result<Vec<String>> {
    let mut old = Vec::new();
    for schema in snapshots {
        if !snapshot::records_lengths(&path_of(&schema.table_name))? {
            old.push(schema.table_name.clone());
        }
    }
    Ok(old)
}
