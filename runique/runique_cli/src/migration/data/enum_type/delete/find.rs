use super::DeleteEnumType;
use crate::migration::{data::enum_type::rename::RenameEnumType, types::ParsedEnum};

/// The enums the database has and no model declares any more, those
/// `renamed` aside, with the values they hold. An enum a table of `paused`
/// uses stays: the table is still there.
pub(crate) fn find(
    previous: &[ParsedEnum],
    current: &[ParsedEnum],
    renamed: &[RenameEnumType],
    paused: &[String],
) -> Vec<DeleteEnumType> {
    previous
        .iter()
        .filter(|known| {
            !current.iter().any(|declared| declared.name == known.name)
                && !renamed.iter().any(|rename| rename.from == known.name)
                && !known
                    .places
                    .iter()
                    .any(|place| paused.contains(&place.table))
        })
        .map(|gone| DeleteEnumType {
            name: gone.name.clone(),
            values: gone.values.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::enum_column::EnumPlace;

    /// The enum `name`, used by a column of `table`.
    fn known(name: &str, table: &str) -> ParsedEnum {
        ParsedEnum {
            name: name.into(),
            values: vec!["Big".into(), "Small".into()],
            places: vec![EnumPlace {
                table: table.into(),
                column: "kind".into(),
            }],
            changes: Vec::new(),
        }
    }

    fn deleted(name: &str) -> DeleteEnumType {
        DeleteEnumType {
            name: name.into(),
            values: vec!["Big".into(), "Small".into()],
        }
    }

    #[test]
    fn an_enum_no_model_declares_any_more_is_dropped_with_its_values() {
        let previous = [known("size", "plats"), known("mood", "menus")];
        let current = [known("mood", "menus")];
        assert_eq!(find(&previous, &current, &[], &[]), [deleted("size")]);
    }

    // The enum left its table for another one: a model still declares it.
    #[test]
    fn an_enum_used_by_another_table_stays() {
        let (previous, current) = ([known("size", "plats")], [known("size", "menus")]);
        assert!(find(&previous, &current, &[], &[]).is_empty());
    }

    #[test]
    fn a_renamed_enum_is_not_dropped() {
        let (previous, current) = ([known("size", "plats")], [known("format", "plats")]);
        let renamed = [RenameEnumType {
            from: "size".into(),
            to: "format".into(),
        }];
        assert!(find(&previous, &current, &renamed, &[]).is_empty());
    }

    #[test]
    fn the_enum_of_a_paused_table_stays() {
        let previous = [known("size", "plats")];
        assert!(find(&previous, &[], &[], &["plats".to_string()]).is_empty());
        assert_eq!(
            find(&previous, &[], &[], &["menus".to_string()]),
            [deleted("size")]
        );
    }
}
