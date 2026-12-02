//! What follows a table rename in the snapshot a table is compared to.
use crate::migration::{
    builder_data::rename::RenameFound,
    data::{
        index::rename::RenameIndex,
        key::rename::RenameKey,
        table::{self, rename::RenameTable},
    },
    types::{ParsedSchema, TableRenames},
    utils::brought_in_line,
};

/// Brings `previous`, the snapshot `current` is compared to, in line with the
/// table renames of this run (`renames`), so the diff only sees what the
/// developer really changed. What it takes out of the diff is returned: the
/// table's own rename when the snapshot is the one of its former name, the
/// keys whose name holds a renamed table, and the indexes named after the
/// former table. The keys and the indexes are what the variant `rename`
/// found, put here by table.
pub fn follow_renames(
    previous: &mut ParsedSchema,
    current: &ParsedSchema,
    renames: &[RenameTable],
) -> TableRenames {
    let keys = RenameFound::collect_keys(previous, current, renames).keys();
    let indexes = RenameFound::collect_indexes(previous, current).indexes();
    let key_sides: Vec<_> = keys.iter().map(RenameKey::sides).collect();
    let index_sides: Vec<_> = indexes.iter().map(RenameIndex::sides).collect();
    previous.foreign_keys = brought_in_line(&previous.foreign_keys, &key_sides);
    previous.indexes = brought_in_line(&previous.indexes, &index_sides);
    let old_table = table::rename::former_name(previous, current);
    let renamed = old_table != current.table_name;
    TableRenames {
        from: renamed.then_some(old_table),
        keys: keys.into_iter().map(|rename| rename.key).collect(),
        indexes: indexes
            .into_iter()
            .map(|rename| (rename.from, rename.to))
            .collect(),
    }
}
