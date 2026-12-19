use crate::migration::{
    data::{runtime_call, text},
    types::ParsedIndex,
};

/// The index `index` dropped from the table `table`, through Runique
/// (`migration::runtime`): MySQL may need it for a foreign key.
pub(crate) fn write(table: &str, index: &ParsedIndex) -> String {
    runtime_call("drop_index", &[text(table), text(&index.name)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index::sample_index;

    #[test]
    fn the_index_is_named_to_the_runtime_with_its_table() {
        assert_eq!(
            write("library", &sample_index("idx_books_by_title", "title")),
            "        runique_cli::migration::runtime::drop_index(manager, \"library\", \"idx_books_by_title\").await?;\n\n"
        );
    }
}
