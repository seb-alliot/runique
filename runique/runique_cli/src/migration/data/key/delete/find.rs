use super::DeleteKey;
use crate::migration::{
    data::key::{not_in, rename::RenameKey},
    types::ParsedSchema,
    utils::brought_in_line,
};

/// The keys the snapshot has and the model has no more, those `renamed`
/// aside: a key that only changes its name is not removed. `named_for`: the
/// name the table had when its keys were named.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    renamed: &[RenameKey],
    named_for: &str,
) -> Vec<DeleteKey> {
    let sides: Vec<_> = renamed.iter().map(RenameKey::sides).collect();
    let in_line = brought_in_line(&previous.foreign_keys, &sides);
    not_in(&in_line, &current.foreign_keys)
        .into_iter()
        .map(|key| DeleteKey {
            table: current.table_name.clone(),
            key,
            named_for: named_for.to_string(),
        })
        .collect()
}
