use super::RenameKey;
use crate::migration::{
    data::{
        column::rename::RenameColumn,
        key::{fk_constraint_name, key_now},
        table::rename::RenameTable,
    },
    types::{ParsedSchema, RenamedKey},
};

/// The keys of `previous` whose name holds a renamed table: its own, when
/// its name is not the one of `current`, or the one of a target among
/// `tables`, the table renames of the run.
///
/// A key is renamed when it says the same thing once the renames are
/// applied: the model then declares it as it is now. One that changed
/// otherwise, its column renamed among `columns` included, is left to what
/// is created and deleted: removed under its old name, added under its new
/// one.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    tables: &[RenameTable],
    columns: &[RenameColumn],
) -> Vec<RenameKey> {
    let renamed = previous.table_name != current.table_name;
    let mut keys = Vec::new();
    for fk in &previous.foreign_keys {
        let Some(now) = key_now(fk, tables, columns) else {
            continue;
        };
        if (renamed || now.to_table != fk.to_table) && current.foreign_keys.contains(&now) {
            let name =
                |table: &str, target: &str| fk_constraint_name(table, &fk.from_column, target);
            keys.push(RenameKey {
                table: current.table_name.clone(),
                key: RenamedKey {
                    old_name: name(&previous.table_name, &fk.to_table),
                    name: name(&current.table_name, &now.to_table),
                    old_target: fk.to_table.clone(),
                    target_at_run: now.to_table.clone(),
                    key: now,
                },
            });
        }
    }
    keys
}
