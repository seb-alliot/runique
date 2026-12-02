use super::CreateKey;
use crate::migration::{
    data::key::{not_in, rename::RenameKey},
    types::ParsedSchema,
    utils::brought_in_line,
};

/// The keys the model has and the snapshot has not, those `renamed` aside:
/// a key that only changes its name is not created.
pub(crate) fn find(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    renamed: &[RenameKey],
) -> Vec<CreateKey> {
    let sides: Vec<_> = renamed.iter().map(RenameKey::sides).collect();
    let in_line = brought_in_line(&previous.foreign_keys, &sides);
    not_in(&current.foreign_keys, &in_line)
        .into_iter()
        .map(|key| CreateKey {
            table: current.table_name.clone(),
            key,
        })
        .collect()
}
