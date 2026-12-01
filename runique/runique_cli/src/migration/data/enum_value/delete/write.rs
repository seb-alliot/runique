/// A value taken out of an enum: nothing is run, the migration says what is
/// left to do by hand.
pub(crate) fn write(enum_name: &str, value: &str) -> String {
    format!(
        "        // WARNING: value {value:?} removed from {enum_name:?} — manual migration required (Postgres cannot drop an enum value).\n\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_migration_names_the_value_and_its_enum_and_runs_nothing() {
        let written = write("genre", "Essai");
        assert!(
            written
                .trim_start()
                .starts_with("// WARNING: value \"Essai\" removed from \"genre\"")
        );
        assert!(!written.contains("runtime::"), "{written}");
    }
}
