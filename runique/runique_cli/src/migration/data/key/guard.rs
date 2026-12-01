use crate::migration::data::RUNTIME;

/// What a migration that changes the keys of the existing table `table`
/// runs first, in `up` and in `down`: the engine is asked whether it can,
/// before any statement of the migration.
pub(crate) fn key_changes_guard(table: &str) -> String {
    format!("        {RUNTIME}key_changes_supported(manager, \"{table}\")?;\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guard_asks_the_runtime_for_the_table_and_stops_on_its_refusal() {
        assert_eq!(
            key_changes_guard("books"),
            "        runique_cli::migration::runtime::key_changes_supported(manager, \"books\")?;\n\n"
        );
    }
}
