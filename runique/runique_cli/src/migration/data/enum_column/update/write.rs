use crate::migration::{
    data::{column, enum_type},
    types::ParsedColumn,
};

/// A column entering or leaving an enum, one direction of it: `from` is the
/// column as it is, `to` what it becomes. It is a change of type like
/// another, written as one, with the rest of its definition.
///
/// The enum a column enters exists by then: created by its own migration,
/// earlier in the run, when it is new. The one it leaves is dropped once the
/// column is off it.
pub(crate) fn write(table: &str, from: &ParsedColumn, to: &ParsedColumn) -> String {
    let mut out = column::update::write(table, from, to);
    let from_is_enum = !from.enum_string_values.is_empty();
    let to_is_enum = !to.enum_string_values.is_empty();
    if from_is_enum && !to_is_enum {
        let enum_name = from.enum_name.as_deref().unwrap_or(&from.name);
        out.push_str(&enum_type::delete::write(enum_name));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(enum_name: Option<&str>, values: &[&str]) -> ParsedColumn {
        ParsedColumn {
            name: "kind".into(),
            enum_name: enum_name.map(str::to_string),
            enum_string_values: values.iter().map(|value| value.to_string()).collect(),
            ..ParsedColumn::default()
        }
    }

    // The type is dropped when the column leaves it, and in no other case:
    // not when it enters one, not when it goes from an enum to another, not
    // when no enum is involved.
    #[test]
    fn the_old_type_is_dropped_only_when_the_column_leaves_its_enum() {
        let (text, genre) = (column(None, &[]), column(Some("Genre"), &["Roman"]));
        let other = column(Some("Mood"), &["Calm"]);
        let drops = |from: &ParsedColumn, to: &ParsedColumn| {
            write("books", from, to).contains("drop_enum_type")
        };

        assert!(drops(&genre, &text));
        assert!(!drops(&text, &genre));
        assert!(!drops(&genre, &other));
        assert!(!drops(&text, &text));
        assert!(
            write("books", &genre, &text).contains(r#"drop_enum_type(manager, "genre")"#),
            "the type of the column it leaves"
        );
    }
}
