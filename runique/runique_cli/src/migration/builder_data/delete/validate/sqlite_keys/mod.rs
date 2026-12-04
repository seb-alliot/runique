//! Delete 3: a key taken off an existing table, where the engine can't.
use anyhow::Result;

use super::Delete;
use crate::migration::{types::KeySupport, utils::refuse_key_change};

/// Refuses the first key taken off a table that stays when the engine
/// can't change the keys of a table in place. The keys of a table dropped
/// in the run go with it, and are not concerned.
pub(super) fn sqlite_keys<'a>(
    couples: impl Iterator<Item = &'a Delete>,
    keys: KeySupport,
) -> Result<()> {
    let tables = couples.filter_map(|couple| match couple {
        Delete::Key(removed) => Some(removed.table.as_str()),
        _ => None,
    });
    refuse_key_change(tables, keys)
}
