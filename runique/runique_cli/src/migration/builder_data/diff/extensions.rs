//! Every `extend!{}` block against its snapshot.
use crate::migration::*;

/// Computes the diff of every `extend!{}` block, from what the read handed
/// over: `extensions` are the blocks, one per framework table, `snapshots`
/// what was last applied for them. Nothing is read, nothing is written.
/// Returns the schema and its changes for each table that actually changed.
pub fn plan_extend_changes(
    extensions: &[ParsedSchema],
    snapshots: &[ParsedSchema],
) -> Vec<(ParsedSchema, Changes)> {
    let mut extend_schemas: Vec<ParsedSchema> = extensions.to_vec();
    // A block removed since its columns were applied leaves its snapshot
    // behind: compared as a block without a field, every column it added
    // becomes a column to drop, guarded like any other.
    for snapshot in snapshots {
        if !extend_schemas
            .iter()
            .any(|s| s.table_name == snapshot.table_name)
        {
            extend_schemas.push(ParsedSchema {
                table_name: snapshot.table_name.clone(),
                ..Default::default()
            });
        }
    }

    let mut planned: Vec<(ParsedSchema, Changes)> = Vec::new();
    for ext_schema in extend_schemas {
        let changes = match snapshots
            .iter()
            .find(|s| s.table_name == ext_schema.table_name)
        {
            Some(previous) => diff_schemas(previous, &ext_schema),
            // First time — all columns are new (ADD COLUMN). Never a new
            // table: the framework's already exists.
            None => Changes {
                table_name: ext_schema.table_name.clone(),
                added_columns: ext_schema.columns.clone(),
                ..Default::default()
            },
        };

        if changes.is_empty() {
            continue;
        }
        planned.push((ext_schema, changes));
    }

    planned
}
