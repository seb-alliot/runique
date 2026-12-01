use crate::migration::{
    data::{enum_type::type_name, runtime_call, text},
    types::EnumPlace,
};

/// Renames the value `from` of the enum `name`, through Runique, once for
/// the enum: in its type where it has one, in the rows of each of `places`
/// where its columns are text.
pub(crate) fn write(name: &str, from: &str, to: &str, places: &[EnumPlace]) -> String {
    let places = places
        .iter()
        .map(|place| format!("({}, {})", text(&place.table), text(&place.column)))
        .collect::<Vec<_>>()
        .join(", ");
    runtime_call(
        "rename_enum_value",
        &[
            text(&type_name(name)),
            text(from),
            text(to),
            format!("&[{places}]"),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(table: &str, column: &str) -> EnumPlace {
        EnumPlace {
            table: table.into(),
            column: column.into(),
        }
    }

    #[test]
    fn the_value_is_renamed_once_with_every_place_that_holds_it() {
        assert_eq!(
            write(
                "Genre",
                "Roman",
                "Novel",
                &[place("books", "genre"), place("books_moods", "value")]
            ),
            "        runique_cli::migration::runtime::rename_enum_value(manager, \"genre\", \"Roman\", \"Novel\", &[(\"books\", \"genre\"), (\"books_moods\", \"value\")]).await?;\n\n"
        );
    }

    #[test]
    fn an_enum_no_column_uses_is_renamed_with_no_place() {
        assert!(write("genre", "a", "b", &[]).contains("\"b\", &[]).await?;"));
    }
}
