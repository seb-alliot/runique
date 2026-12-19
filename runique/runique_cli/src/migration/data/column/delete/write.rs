use crate::migration::data::{runtime_call, text};

/// The one instruction of an ALTER that loses data, through Runique
/// (`migration::runtime`), which does it as the engine needs.
pub(crate) fn write(table: &str, name: &str) -> String {
    runtime_call("drop_column", &[text(table), text(name)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_column_is_named_to_the_runtime_with_its_table() {
        assert_eq!(
            write("books", "title"),
            "        runique_cli::migration::runtime::drop_column(manager, \"books\", \"title\").await?;\n\n"
        );
    }
}
