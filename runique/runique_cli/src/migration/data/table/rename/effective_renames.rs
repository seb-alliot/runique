use super::{check::check, find::find};
use crate::migration::{builder_data::read::treat::NameChange, types::ParsedSchema};
use anyhow::Result;

/// The declared renames that hold, as (former table, table), once checked:
/// two tables can't both come from one.
pub fn effective_renames(
    declared: &[NameChange],
    schemas: &[ParsedSchema],
    paused: &[String],
    snapshots: &[ParsedSchema],
) -> Result<Vec<(String, String)>> {
    let renames = find(declared, schemas, paused, snapshots);
    check(&renames)?;
    Ok(renames)
}
