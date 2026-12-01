use crate::migration::data::enum_value::not_in;

/// The values the snapshot has and the model has no more, the old side of a
/// rename aside, in the order the snapshot holds them.
pub(crate) fn find(
    previous: &[String],
    current: &[String],
    renamed: &[(String, String)],
) -> Vec<String> {
    not_in(previous, current, |value| {
        renamed.iter().any(|(old, _)| old == value)
    })
}
