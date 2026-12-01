use crate::migration::data::{by_manager, key::drop_statement};

/// A key as a snapshot removes it: a plain statement.
pub(crate) fn snapshot_key(table: &str, name: &str) -> String {
    let statement = drop_statement(table, name, "                ");
    format!(
        "{}\n",
        by_manager("drop_foreign_key", &statement, "        ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_removes_a_key_by_a_plain_statement() {
        assert_eq!(
            snapshot_key("books", "k"),
            "        manager\n            .drop_foreign_key(\n                ForeignKey::drop()\n                    .table(Alias::new(\"books\"))\n                    .name(\"k\")\n                    .to_owned(),\n            )\n            .await?;\n\n"
        );
    }
}
