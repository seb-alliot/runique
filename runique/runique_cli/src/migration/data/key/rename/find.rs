use crate::migration::types::{ParsedFk, ParsedSchema, RenamedKey};

/// The keys of `previous` whose name holds a renamed table: `old_table` is
/// the name `previous` had, `renamed` whether it differs from the one of
/// `current`, `renames` the table renames of the run (old name, new name).
///
/// A key is renamed when it says the same thing once the renames are
/// applied: `previous` then holds it as it is now. One that changed
/// otherwise is left to the diff: removed under its old name, added under
/// its new one.
pub(crate) fn find(
    previous: &mut ParsedSchema,
    current: &ParsedSchema,
    old_table: &str,
    renamed: bool,
    renames: &[(String, String)],
) -> Vec<RenamedKey> {
    let name_now = |table: &str| {
        renames
            .iter()
            .find(|(old, _)| old == table)
            .map_or(table, |(_, new)| new.as_str())
            .to_string()
    };
    let mut keys = Vec::new();
    for fk in &mut previous.foreign_keys {
        let target = name_now(&fk.to_table);
        if !renamed && target == fk.to_table {
            continue;
        }
        let now = ParsedFk {
            to_table: target,
            ..fk.clone()
        };
        if current.foreign_keys.contains(&now) {
            keys.push(RenamedKey {
                old_table: old_table.to_string(),
                old_target: fk.to_table.clone(),
                target_at_run: now.to_table.clone(),
                key: now.clone(),
            });
            *fk = now;
        }
    }
    keys
}
