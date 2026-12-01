use super::*;

/// The enum types `columns` need, as (name, values): one per enum column.
pub(super) fn enum_types(columns: &[ParsedColumn]) -> Vec<(&str, &[String])> {
    columns
        .iter()
        .filter(|column| !column.enum_string_values.is_empty())
        .map(|column| {
            (
                column.enum_name.as_deref().unwrap_or(&column.name),
                column.enum_string_values.as_slice(),
            )
        })
        .collect()
}
