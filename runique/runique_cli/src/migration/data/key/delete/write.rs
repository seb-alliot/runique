use crate::migration::data::RUNTIME;

/// The key `name` removed from the existing table `table`, through Runique
/// (`migration::runtime`), which does it as the engine needs.
pub(crate) fn write(table: &str, name: &str) -> String {
    format!(
        "        {RUNTIME}drop_foreign_key(manager, \"{table}\", \"{name}\")\n            .await?;\n\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_named_to_the_runtime_with_its_table() {
        assert_eq!(
            write("books", "k"),
            "        runique_cli::migration::runtime::drop_foreign_key(manager, \"books\", \"k\")\n            .await?;\n\n"
        );
    }
}
