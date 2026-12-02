use super::UpdateEnumColumn;
use crate::migration::{data::column::update::UpdateColumn, utils::enum_name_of};

/// The column `updated` as one that enters an enum or leaves it, found
/// among the columns redefined. `None` for any other redefinition: two
/// enums with different values are not a change of the column.
pub(crate) fn find(updated: &UpdateColumn) -> Option<UpdateEnumColumn> {
    let (was_enum, is_enum) = (
        !updated.from.enum_string_values.is_empty(),
        !updated.to.enum_string_values.is_empty(),
    );
    let in_enum = match (was_enum, is_enum) {
        (false, true) => &updated.to,
        (true, false) => &updated.from,
        (true, true) | (false, false) => return None,
    };
    Some(UpdateEnumColumn {
        table: updated.table.clone(),
        column: updated.name.clone(),
        enum_name: enum_name_of(in_enum),
        from: updated.from.clone(),
        to: updated.to.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::types::ParsedColumn;

    fn column(enum_name: Option<&str>, values: &[&str]) -> ParsedColumn {
        ParsedColumn {
            name: "kind".into(),
            enum_name: enum_name.map(str::to_string),
            enum_string_values: values.iter().map(|value| value.to_string()).collect(),
            ..Default::default()
        }
    }

    fn updated(from: &ParsedColumn, to: &ParsedColumn) -> UpdateColumn {
        UpdateColumn {
            table: "books".into(),
            name: "kind".into(),
            from: from.clone(),
            to: to.clone(),
        }
    }

    #[test]
    fn a_column_is_found_when_it_enters_an_enum_or_leaves_it_and_only_then() {
        let (text, genre) = (column(None, &[]), column(Some("Genre"), &["Roman"]));
        let couple = |from: &ParsedColumn, to: &ParsedColumn| UpdateEnumColumn {
            table: "books".into(),
            column: "kind".into(),
            enum_name: "genre".into(),
            from: from.clone(),
            to: to.clone(),
        };

        assert_eq!(find(&updated(&text, &genre)), Some(couple(&text, &genre)));
        assert_eq!(find(&updated(&genre, &text)), Some(couple(&genre, &text)));
        assert_eq!(find(&updated(&text, &text)), None);
        let other = column(Some("Genre"), &["Roman", "Essai"]);
        assert_eq!(find(&updated(&genre, &other)), None);
    }
}
