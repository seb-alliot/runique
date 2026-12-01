use crate::migration::data::enum_value::not_in;

/// The values the model has and the snapshot has not, the new side of a
/// rename aside, in the order the model declares them.
pub(crate) fn find(
    previous: &[String],
    current: &[String],
    renamed: &[(String, String)],
) -> Vec<String> {
    not_in(current, previous, |value| {
        renamed.iter().any(|(_, new)| new == value)
    })
}
