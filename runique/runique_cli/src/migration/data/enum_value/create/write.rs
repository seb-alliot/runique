use crate::migration::data::{enum_type::written_name, runtime_call, text};

/// Adds `value` to the enum `name`, through Runique: to its type, unless it
/// has it already.
pub(crate) fn write(name: &str, value: &str) -> String {
    runtime_call("add_enum_value", &[text(&written_name(name)), text(value)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_value_is_added_as_given_to_the_type_named_in_lowercase() {
        assert_eq!(
            write("Genre", "Essai"),
            "        runique_cli::migration::runtime::add_enum_value(manager, \"genre\", \"Essai\").await?;\n\n"
        );
    }
}
