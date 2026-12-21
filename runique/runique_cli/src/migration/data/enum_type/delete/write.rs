use crate::migration::data::{enum_type::written_name, runtime_call, text};

/// Drops the Postgres enum type `name`, through Runique: the type is only
/// dropped once no column uses it any more (an enum shared by several tables
/// stays until the last one is gone), and never with a cascade. Every type
/// drop of the generator goes through here.
pub(crate) fn write(name: &str) -> String {
    runtime_call("drop_enum_type", &[text(&written_name(name))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_type_is_dropped_by_its_lowercase_name() {
        assert_eq!(
            write("Genre"),
            "        runique_cli::migration::runtime::drop_enum_type(manager, \"genre\").await?;\n\n"
        );
    }
}
