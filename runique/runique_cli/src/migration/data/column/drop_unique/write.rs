use crate::migration::data::{runtime_call, text};

/// Takes away the uniqueness of `column`, through Runique: the engine names
/// the constraint itself, so only the database knows what to drop.
pub(crate) fn write(table: &str, column: &str) -> String {
    runtime_call("drop_unique", &[text(table), text(column)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_uniqueness_is_dropped_by_its_table_and_its_column() {
        assert_eq!(
            write("books", "title"),
            "        runique_cli::migration::runtime::drop_unique(manager, \"books\", \"title\").await?;\n\n"
        );
    }
}
