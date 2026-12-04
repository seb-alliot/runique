use anyhow::Result;

use super::read_all_enum_snapshots;
use crate::migration::{builder_data::read::validate::validate_files, types::ParsedEnum};

/// The snapshots of `snapshots/enums/`, once they are read
/// (`read_all_enum_snapshots`) and what could not be read is refused
/// (`validate_files`): each `.rs` must parse and describe the enum its file
/// is named after.
pub fn read_enum_snapshots(migrations_path: &str) -> Result<Vec<ParsedEnum>> {
    let mut unreadable = Vec::new();
    let enums = read_all_enum_snapshots(migrations_path, &mut unreadable);
    validate_files(unreadable)?;
    Ok(enums)
}
