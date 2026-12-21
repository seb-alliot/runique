use crate::migration::{
    data::{
        enum_type::written_name,
        enum_value::{delete::DeleteEnumValue, place_list},
        runtime_call, text,
    },
    types::EnumPlace,
};

/// A value taken out of an enum. Merged into another, its rows take that
/// one, through Runique, once for the enum; the file says what `down` can't
/// undo. Without a word on its rows, nothing is run: no column of the models
/// uses it.
pub(crate) fn write(removed: &DeleteEnumValue) -> String {
    let DeleteEnumValue {
        enum_name,
        value,
        change_to,
        places,
    } = removed;
    match change_to {
        None => format!(
            "        // WARNING: value {value:?} removed from {:?} — manual migration required (Postgres cannot drop an enum value).\n\n",
            enum_name.trim_matches('"')
        ),
        Some(to) => merged(enum_name, value, to, places),
    }
}

fn merged(enum_name: &str, value: &str, to: &str, places: &[EnumPlace]) -> String {
    let call = runtime_call(
        "merge_enum_value",
        &[
            text(&written_name(enum_name)),
            text(value),
            text(to),
            place_list(places),
        ],
    );
    format!(
        "        // WARNING: the rows on {value:?} take {to:?}. `down` gives {value:?} back to the enum,\n        // but can't tell these rows from the others: they stay on {to:?}.\n{call}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn removed(change_to: Option<&str>) -> DeleteEnumValue {
        let place = |table: &str, column: &str| EnumPlace {
            table: table.into(),
            column: column.into(),
        };
        DeleteEnumValue {
            enum_name: "Genre".into(),
            value: "Poesie".into(),
            change_to: change_to.map(str::to_string),
            places: vec![place("books", "genre"), place("books_moods", "value")],
        }
    }

    #[test]
    fn the_migration_names_the_value_and_its_enum_and_runs_nothing() {
        let written = write(&removed(None));
        assert_eq!(
            written,
            "        // WARNING: value \"Poesie\" removed from \"Genre\" — manual migration required (Postgres cannot drop an enum value).\n\n"
        );
        assert!(!written.contains("runtime::"), "{written}");
    }

    #[test]
    fn a_merged_value_is_handed_to_the_runtime_with_every_place_that_holds_it() {
        assert_eq!(
            write(&removed(Some("Roman"))),
            "        // WARNING: the rows on \"Poesie\" take \"Roman\". `down` gives \"Poesie\" back to the enum,\n        // but can't tell these rows from the others: they stay on \"Roman\".\n        runique_cli::migration::runtime::merge_enum_value(manager, \"genre\", \"Poesie\", \"Roman\", &[(\"books\", \"genre\"), (\"books_moods\", \"value\")]).await?;\n\n"
        );
    }
}
