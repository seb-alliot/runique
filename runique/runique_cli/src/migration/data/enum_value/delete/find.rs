use super::DeleteEnumValue;
use crate::migration::{
    data::enum_value::{not_in, rename::RenameEnumValue},
    types::ParsedEnum,
};

/// The values the snapshot has and the model has no more, the old side of a
/// rename aside, in the order the snapshot holds them. A value the models
/// merge into one the enum already had (`changed_from` on that value) says
/// which.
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
        change_to: current
            .changes
            .iter()
            .find(|change| change.from == value && previous.values.contains(&change.to))
            .map(|change| change.to.clone()),
        places: current.places.clone(),
        value,
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::builder_data::read::treat::NameChange;

    fn genre(values: &[&str], changes: &[(&str, &str)]) -> ParsedEnum {
        ParsedEnum {
            name: "genre".into(),
            values: values.iter().map(|value| value.to_string()).collect(),
            places: Vec::new(),
            changes: changes
                .iter()
                .map(|(from, to)| NameChange {
                    from: from.to_string(),
                    to: to.to_string(),
                })
                .collect(),
        }
    }

    // Merged into a value the enum had: its rows take it. Declared toward a
    // value that is new, it is a rename, found by `rename`, not here.
    #[test]
    fn a_value_merged_into_one_the_enum_had_says_which() {
        let previous = genre(&["Roman", "Policier", "Poesie"], &[]);
        for (changes, expected) in [
            (vec![("Poesie", "Roman")], Some("Roman")),
            (vec![], None),
            (vec![("Poesie", "Essai")], None),
            (vec![("Essai", "Roman")], None),
        ] {
            let current = genre(&["Roman", "Policier", "Essai"], &changes);
            let found = find(&previous, &current, &[]);
            assert_eq!(found.len(), 1, "{changes:?}");
            assert_eq!(found[0].value, "Poesie");
            assert_eq!(found[0].change_to.as_deref(), expected, "{changes:?}");
        }
    }
}
