use crate::migration::types::ParsedIndex;

/// An index as a snapshot drops it: a plain statement.
pub(crate) fn snapshot_index(table: &str, index: &ParsedIndex) -> String {
    format!(
        "        manager\n            .drop_index(Index::drop().name(\"{}\").table(Alias::new(\"{table}\")).to_owned())\n            .await?;\n\n",
        index.name
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index::sample_index;

    #[test]
    fn a_snapshot_drops_an_index_by_its_name_and_its_table() {
        assert_eq!(
            snapshot_index("library", &sample_index("idx_books_by_title", "title")),
            "        manager\n            .drop_index(Index::drop().name(\"idx_books_by_title\").table(Alias::new(\"library\")).to_owned())\n            .await?;\n\n"
        );
    }
}
