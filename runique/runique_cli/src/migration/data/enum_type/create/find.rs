use super::CreateEnumType;
use crate::migration::{
    data::enum_type::rename::RenameEnumType, types::ParsedEnum, utils::snapshot_of,
};

/// The enums the models declare and the database doesn't have, under their
/// name or under the one they had before one of `renamed`: each is created
/// with its values, in the order of `current`.
pub(crate) fn find(
    previous: &[ParsedEnum],
    current: &[ParsedEnum],
    renamed: &[RenameEnumType],
) -> Vec<CreateEnumType> {
    let sides: Vec<_> = renamed.iter().map(RenameEnumType::sides).collect();
    current
        .iter()
        .filter(|declared| {
            snapshot_of(&declared.name, previous, &sides, |known| &known.name).is_none()
        })
        .map(|declared| CreateEnumType {
            name: declared.name.clone(),
            values: declared.values.clone(),
        })
        .collect()
}
