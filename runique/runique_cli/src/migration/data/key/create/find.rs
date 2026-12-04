use super::CreateKey;
use crate::migration::{
    data::key::{key_identity, rename::RenameKey},
    types::ParsedSchema,
    utils::{brought_in_line, not_in},
};

/// The keys the model has and the snapshot has not, those `renamed` aside:
/// a key that only changes its name is not created.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    renamed: &[RenameKey],
) -> Vec<CreateKey> {
    let in_line = brought_in_line(&previous.foreign_keys, renamed.iter().map(RenameKey::sides));
    not_in(&current.foreign_keys, &in_line, key_identity)
        .into_iter()
        .map(|key| CreateKey {
            table: current.table_name.clone(),
            key,
        })
        .collect()
}
