use crate::migration::{
    data::{key::statement, runtime_call_lines},
    types::ParsedFk,
};

/// The key `key` added to the existing table `table` under `name`, pointing
/// to `target`, through Runique (`migration::runtime`), which does it as the
/// engine needs.
pub(crate) fn write(table: &str, name: &str, key: &ParsedFk, target: &str) -> String {
    runtime_call_lines(
        "add_foreign_key",
        &[
            format!("            \"{table}\""),
            format!(
                "{}\n                .to_owned()",
                statement(name, table, key, target, "            ")
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::key::sample_key;

    #[test]
    fn the_key_is_handed_to_the_runtime_with_its_table() {
        assert_eq!(
            write(
                "books",
                "books_author_id_authors_fkey",
                &sample_key(),
                "authors"
            ),
            "        runique_cli::migration::runtime::add_foreign_key(\n            manager,\n            \"books\",\n            ForeignKey::create()\n                .name(\"books_author_id_authors_fkey\")\n                .from(Alias::new(\"books\"), Alias::new(\"author_id\"))\n                .to(Alias::new(\"authors\"), Alias::new(\"id\"))\n                .on_delete(ForeignKeyAction::Cascade)\n                .on_update(ForeignKeyAction::NoAction)\n                .to_owned(),\n        )\n        .await?;\n\n"
        );
    }
}
