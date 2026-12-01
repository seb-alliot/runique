use crate::migration::{
    data::{by_manager, key::statement},
    types::ParsedFk,
};

/// A key as a snapshot keeps it: a statement of its own, never inline.
pub(crate) fn snapshot_key(table: &str, name: &str, key: &ParsedFk) -> String {
    let statement = statement(name, table, key, &key.to_table, "                ");
    format!(
        "{}\n",
        by_manager("create_foreign_key", &statement, "        ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::key::sample_key;

    #[test]
    fn a_snapshot_keeps_a_key_as_a_plain_statement() {
        assert_eq!(
            snapshot_key("books", "k", &sample_key()),
            "        manager\n            .create_foreign_key(\n                ForeignKey::create()\n                    .name(\"k\")\n                    .from(Alias::new(\"books\"), Alias::new(\"author_id\"))\n                    .to(Alias::new(\"authors\"), Alias::new(\"id\"))\n                    .on_delete(ForeignKeyAction::Cascade)\n                    .on_update(ForeignKeyAction::NoAction)\n                    .to_owned(),\n            )\n            .await?;\n\n"
        );
    }
}
