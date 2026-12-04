use super::DeleteKey;
use crate::migration::{
    data::key::{key_identity, rename::RenameKey},
    types::ParsedSchema,
    utils::{brought_in_line, not_in},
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
    let in_line = brought_in_line(&previous.foreign_keys, renamed.iter().map(RenameKey::sides));
    not_in(&in_line, &current.foreign_keys, key_identity)
        .into_iter()
        .map(|key| DeleteKey {
            table: current.table_name.clone(),
            key,
            named_for: named_for.to_string(),
        })
        .collect()
}
