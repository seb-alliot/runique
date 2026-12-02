use super::RenameEnumValue;
use crate::migration::types::ParsedEnum;

/// From the old value to the new one, with the places of the enum. A rename
/// is ONE logical operation: its values are left out of what is added and
/// dropped, so the generator can rename the value instead of adding one,
/// dropping the other and losing the rows. Found by position: same index,
/// value changed, old value gone, new value fresh.
pub(crate) fn find(previous: &ParsedEnum, current: &ParsedEnum) -> Vec<RenameEnumValue> {
    current
        .values
        .iter()
        .enumerate()
        .filter_map(|(index, new)| {
            let old = previous.values.get(index)?;
            (old != new && !current.values.contains(old) && !previous.values.contains(new)).then(
                || RenameEnumValue {
                    enum_name: current.name.clone(),
                    from: old.clone(),
                    to: new.clone(),
                    places: current.places.clone(),
                },
            )
        })
        .collect()
}
