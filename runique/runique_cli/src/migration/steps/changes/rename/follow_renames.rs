//! What follows a table rename in the snapshot a table is compared to.
use crate::migration::{
    data::{index, key, table},
    types::{ParsedSchema, TableRenames},
};

/// Brings `previous`, the snapshot `current` is compared to, in line with the
/// table renames of this run (`renames`: old name, new name), so the diff
/// only sees what the developer really changed. What it takes out of the
/// diff is returned: the table's own rename when the snapshot is the one of
/// its former name, the keys whose name holds a renamed table, and the
/// indexes named after the former table.
pub fn follow_renames(
    previous: &mut ParsedSchema,
    current: &ParsedSchema,
    renames: &[(String, String)],
) -> TableRenames {
    let old_table = table::rename::former_name(previous, current);
    let renamed = old_table != current.table_name;
    let keys = key::rename::find(previous, current, &old_table, renamed, renames);
    let indexes = if renamed {
        index::rename::find(previous, current)
    } else {
        Vec::new()
    };
    TableRenames {
        from: renamed.then_some(old_table),
        keys,
        indexes,
    }
}
