/// A value taken out of an enum: nothing is run, the migration says what is
/// left to do by hand, and which value its rows are to take when the models
/// merge it into another.
pub(crate) fn write(enum_name: &str, value: &str, change_to: Option<&str>) -> String {
    match change_to {
        None => format!(
            "        // WARNING: value {value:?} removed from {enum_name:?} — manual migration required (Postgres cannot drop an enum value).\n\n"
        ),
        Some(to) => format!(
            "        // WARNING: value {value:?} removed from {enum_name:?}, its rows are to take {to:?} — manual migration required (Postgres cannot drop an enum value).\n\n"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_migration_names_the_value_and_its_enum_and_runs_nothing() {
        let written = write("genre", "Essai", None);
        assert_eq!(
            written,
            "        // WARNING: value \"Essai\" removed from \"genre\" — manual migration required (Postgres cannot drop an enum value).\n\n"
        );
        assert!(!written.contains("runtime::"), "{written}");
    }

    #[test]
    fn a_merged_value_names_the_value_its_rows_take() {
        let written = write("genre", "Poesie", Some("Roman"));
        assert_eq!(
            written,
            "        // WARNING: value \"Poesie\" removed from \"genre\", its rows are to take \"Roman\" — manual migration required (Postgres cannot drop an enum value).\n\n"
        );
        assert!(!written.contains("runtime::"), "{written}");
    }
}
