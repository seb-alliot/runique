use crate::migration::{
    data::{index::create::definition, runtime_call_lines, text},
    types::ParsedIndex,
};

/// The index `from` of `table` takes the name of `to`, through Runique
/// (`migration::runtime`): the engines don't rename an index the same way.
pub(crate) fn write(table: &str, from: &ParsedIndex, to: &ParsedIndex) -> String {
    runtime_call_lines(
        "rename_index",
        &[
            format!("            {}", text(table)),
            format!("            {}", text(&from.name)),
            format!(
                "{}\n                .to_owned()",
                definition(table, to, "            ")
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index::sample_index;

    #[test]
    fn the_index_is_named_as_it_was_then_defined_as_it_is_now() {
        let (old, new) = (sample_index("idx_old", "a"), sample_index("idx_new", "a"));
        assert_eq!(
            write("books", &old, &new),
            "        runique_cli::migration::runtime::rename_index(\n            manager,\n            \"books\",\n            \"idx_old\",\n            Index::create()\n                .name(\"idx_new\")\n                .table(Alias::new(\"books\"))\n                .col(Alias::new(\"a\"))\n                .to_owned(),\n        )\n        .await?;\n\n"
        );
    }
}
