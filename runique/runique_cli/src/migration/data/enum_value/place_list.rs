use crate::migration::{data::text, types::EnumPlace};

/// `places` as a slice of (table, column) of the migration.
pub(super) fn place_list(places: &[EnumPlace]) -> String {
    let places: Vec<String> = places
        .iter()
        .map(|place| format!("({}, {})", text(&place.table), text(&place.column)))
        .collect();
    format!("&[{}]", places.join(", "))
}
