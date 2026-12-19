use super::CreateEnumValue;
use crate::migration::{
    data::enum_value::{not_in, rename::RenameEnumValue},
    types::ParsedEnum,
};

/// The values the model has and the snapshot has not, the new side of a
/// rename aside, in the order the model declares them.
pub(crate) fn find(
    previous: &ParsedEnum,
    current: &ParsedEnum,
    renamed: &[RenameEnumValue],
) -> Vec<CreateEnumValue> {
    not_in(&current.values, &previous.values, |value| {
        renamed.iter().any(|rename| rename.to == *value)
    })
    .into_iter()
    .map(|value| CreateEnumValue {
        enum_name: current.name.clone(),
        value,
        former_values: previous.values.clone(),
        places: previous.places.clone(),
    })
    .collect()
}
