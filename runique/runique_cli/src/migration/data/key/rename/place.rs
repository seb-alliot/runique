//! Where each renamed key points while its migration runs.
use crate::migration::data::{key::rename::RenameKey, table::rename::RenameTable};

/// `renamed` being the renamed tables in the order their migrations run,
/// before every other table of the run: a renamed key (`keys`) that points
/// to a table renamed later names it as it still is, and follows it when
/// its turn comes.
pub fn resolve_renamed_keys<'a>(
    renamed: &[RenameTable],
    keys: impl Iterator<Item = &'a mut RenameKey>,
) {
    for key in keys {
        // A table that keeps its name runs after every renamed one.
        let Some(place) = renamed.iter().position(|table| table.to == key.table) else {
            continue;
        };
        if let Some(later) = renamed[place + 1..]
            .iter()
            .find(|later| later.to == key.key.key.to_table)
        {
            key.key.target_at_run = later.from.clone();
        }
    }
}
