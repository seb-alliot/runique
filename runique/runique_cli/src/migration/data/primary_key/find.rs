use crate::migration::types::{ColumnType, ParsedSchema};

/// How the primary key of `current` differs from the one its snapshot
/// (`previous`) recorded: its columns, their order or their types. `None`
/// when they are the same, or when a side has no key to compare.
pub fn find(previous: &ParsedSchema, current: &ParsedSchema) -> Option<String> {
    let old = key_of(previous);
    let new = key_of(current);
    if old.is_empty() || new.is_empty() || old == new {
        return None;
    }
    Some(format!(
        "  {}: {} -> {}",
        current.table_name,
        shown(&old),
        shown(&new)
    ))
}

/// The columns of the primary key of `schema`, in its order.
fn key_of(schema: &ParsedSchema) -> Vec<(&str, ColumnType)> {
    if let Some(pk) = &schema.primary_key {
        return vec![(&pk.name, pk.col_type)];
    }
    schema
        .key_columns
        .iter()
        .filter_map(|name| schema.columns.iter().find(|column| column.name == *name))
        .map(|column| (column.name.as_str(), column.col_type))
        .collect()
}

fn shown(key: &[(&str, ColumnType)]) -> String {
    let columns: Vec<String> = key
        .iter()
        .map(|(name, col_type)| format!("{name} ({col_type})"))
        .collect();
    columns.join(", ")
}
