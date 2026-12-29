use anyhow::Result;

use crate::migration::{
    builder_data::read::collect_data::snapshots::read_all_enum_snapshots, types::ParsedEnum,
    utils::read_or_refuse,
};

/// The snapshots of `snapshots/enums/`, once they are read
/// (`read_all_enum_snapshots`) and what could not be read is refused
/// (`validate_files`): each `.rs` must parse and describe the enum its file
/// is named after.
pub fn read_enum_snapshots(migrations_path: &str) -> Result<Vec<ParsedEnum>> {
    read_or_refuse(|unreadable| read_all_enum_snapshots(migrations_path, unreadable))
}
