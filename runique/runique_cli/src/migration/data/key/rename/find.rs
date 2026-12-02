use super::RenameKey;
use crate::migration::{
    data::table::rename::RenameTable,
    types::{ParsedFk, ParsedSchema, RenamedKey},
};

/// The keys of `previous` whose name holds a renamed table: its own, when
/// its name is not the one of `current`, or the one of a target among
/// `renames`, the table renames of the run.
///
/// A key is renamed when it says the same thing once the renames are
/// applied: the model then declares it as it is now. One that changed
/// otherwise is left to what is created and deleted: removed under its old
/// name, added under its new one.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    renames: &[RenameTable],
) -> Vec<RenameKey> {
    let renamed = previous.table_name != current.table_name;
    let name_now = |table: &str| {
        renames
            .iter()
            .find(|rename| rename.from == table)
            .map_or(table, |rename| rename.to.as_str())
            .to_string()
    };
    let mut keys = Vec::new();
    for fk in &previous.foreign_keys {
        let target = name_now(&fk.to_table);
        if !renamed && target == fk.to_table {
            continue;
        }
        let now = ParsedFk {
            to_table: target,
            ..fk.clone()
        };
        if current.foreign_keys.contains(&now) {
            keys.push(RenameKey {
                table: current.table_name.clone(),
                key: RenamedKey {
                    old_table: previous.table_name.clone(),
                    old_target: fk.to_table.clone(),
                    target_at_run: now.to_table.clone(),
                    key: now,
                },
            });
        }
    }
    keys
}
