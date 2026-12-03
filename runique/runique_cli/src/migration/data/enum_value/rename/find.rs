use super::RenameEnumValue;
use crate::migration::types::ParsedEnum;

/// From the old value to the new one, with the places of the enum: what the
/// models declare (`Novel [changed_from: "Roman"]`) when the value it names
/// leaves the enum and the value it becomes is new. A rename is ONE logical
/// operation: its values are left out of what is added and dropped, so the
/// rows follow instead of being lost. Nothing is guessed: a value changed
/// without `changed_from` is one dropped and one added. Once applied, or when
/// the value it becomes was already there (a merge, `delete`), the
/// declaration renames nothing.
pub(crate) fn find(previous: &ParsedEnum, current: &ParsedEnum) -> Vec<RenameEnumValue> {
    current
        .changes
        .iter()
        .filter(|change| {
            previous.values.contains(&change.from)
                && !current.values.contains(&change.from)
                && current.values.contains(&change.to)
                && !previous.values.contains(&change.to)
        })
        .map(|change| RenameEnumValue {
            enum_name: current.name.clone(),
            from: change.from.clone(),
            to: change.to.clone(),
            places: current.places.clone(),
        })
        .collect()
}
