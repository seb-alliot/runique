use super::DeleteEnumValue;
use crate::migration::{
    data::enum_value::{not_in, rename::RenameEnumValue},
    types::ParsedEnum,
};

/// The values the snapshot has and the model has no more, the old side of a
/// rename aside, in the order the snapshot holds them.
pub(crate) fn find(
    previous: &ParsedEnum,
    current: &ParsedEnum,
    renamed: &[RenameEnumValue],
) -> Vec<DeleteEnumValue> {
    not_in(&previous.values, &current.values, |value| {
        renamed.iter().any(|rename| rename.from == *value)
    })
    .into_iter()
    .map(|value| DeleteEnumValue {
        enum_name: current.name.clone(),
        value,
    })
    .collect()
}
