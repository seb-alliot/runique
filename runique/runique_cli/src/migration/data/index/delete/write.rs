use crate::migration::{data::index::guarded, types::ParsedIndex};

/// `guard_for`: as for the creation of an index (see `guarded`).
pub(crate) fn write(table: &str, guard_for: Option<&str>, index: &ParsedIndex) -> String {
    let statement = format!(
        "        manager\n            .drop_index(Index::drop().name(\"{}\").table(Alias::new(\"{table}\")).to_owned())\n            .await?;\n",
        index.name
    );
    guarded(table, guard_for, index, statement)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index::sample_index;

    #[test]
    fn an_index_is_dropped_by_its_name_and_its_table() {
        assert_eq!(
            write(
                "library",
                None,
                &sample_index("idx_books_by_title", "title")
            ),
            "        manager\n            .drop_index(Index::drop().name(\"idx_books_by_title\").table(Alias::new(\"library\")).to_owned())\n            .await?;\n\n"
        );
    }
}
