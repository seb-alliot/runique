/// Start of the line a migration that renames a table carries: the name the
/// table had. `migration up` reads it to take the snapshot of that name away.
pub const RENAMED_TABLE: &str = "// runique: renamed table ";

/// The line of a migration that renames the table that was called `from`.
pub(crate) fn renamed_table_line(from: &str) -> String {
    format!("{RENAMED_TABLE}{from}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_names_the_table_as_it_was_called() {
        assert_eq!(
            renamed_table_line("shop"),
            "// runique: renamed table shop\n"
        );
    }
}
