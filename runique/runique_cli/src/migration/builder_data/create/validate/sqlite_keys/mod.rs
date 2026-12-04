//! Create 3: a key added to an existing table, where the engine can't.
use anyhow::Result;

use super::Create;
use crate::migration::{types::KeySupport, utils::refuse_key_change};

/// Refuses the first key added to an existing table when the engine can't
/// change the keys of a table in place. The keys of a table created in the
/// run are written with it, and are not concerned.
pub(super) fn sqlite_keys<'a>(
    couples: impl Iterator<Item = &'a Create>,
    keys: KeySupport,
) -> Result<()> {
    let tables = couples.filter_map(|couple| match couple {
        Create::Key(added) => Some(added.table.as_str()),
        _ => None,
    });
    refuse_key_change(tables, keys)
}
