use super::{check::check, find::find};
use crate::migration::types::ParsedSchema;
use anyhow::Result;

/// The declared renames (`declared`: former table, table) that hold, once
/// checked: two tables can't both come from one.
pub fn effective_renames(
    declared: &[(String, String)],
    schemas: &[ParsedSchema],
    paused: &[String],
    migrations_path: &str,
) -> Result<Vec<(String, String)>> {
    let renames = find(declared, schemas, paused, migrations_path);
    check(&renames)?;
    Ok(renames)
}
