use crate::migration::data::{enum_type::written_name, runtime_call, text};

/// Gives the enum `from` the name `to`, through Runique: its type is renamed
/// in place, and every column that uses it follows.
pub(crate) fn write(from: &str, to: &str) -> String {
    runtime_call(
        "rename_enum_type",
        &[text(&written_name(from)), text(&written_name(to))],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_type_is_changed_from_and_to_lowercase_names() {
        assert_eq!(
            write("Genre", "Category"),
            "        runique_cli::migration::runtime::rename_enum_type(manager, \"genre\", \"category\").await?;\n\n"
        );
    }
}
