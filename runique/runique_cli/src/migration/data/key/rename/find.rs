use super::RenameKey;
use crate::migration::{
    data::{
        column::rename::RenameColumn,
        key::{key_identity, key_now},
        table::rename::RenameTable,
    },
    types::{ParsedSchema, RenamedKey},
};

/// The keys of `previous` that take another name: the one their tables now
/// give them, when their own is not named as in `current` or their target is
/// among `tables`, the table renames of the run; or the one the model gives
/// them, or no longer gives (`as "name"`).
///
/// A key is renamed when it says the same thing once the renames are
/// applied: the model then declares it as it is now. One that changed
/// otherwise, one of its own columns renamed among `columns` included, is left
/// to what is created and deleted: removed under its old name, added under its new
/// one.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    tables: &[RenameTable],
    columns: &[RenameColumn],
) -> Vec<RenameKey> {
    let mut keys = Vec::new();
    for fk in &previous.foreign_keys {
        let Some(now) = key_now(fk, &current.table_name, tables, columns) else {
            continue;
        };
        let Some(declared) = current
            .foreign_keys
            .iter()
            .find(|key| key_identity(key) == key_identity(&now))
        else {
            continue;
        };
        let old_name = fk.name_in(&previous.table_name);
        let name = declared.name_in(&current.table_name);
        if old_name != name {
            keys.push(RenameKey {
                table: current.table_name.clone(),
                key: RenamedKey {
                    old_name,
                    name,
                    old_target: fk.to_table.clone(),
                    target_at_run: declared.to_table.clone(),
                    key: declared.clone(),
                },
            });
        }
    }
    keys
}
