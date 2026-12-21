use crate::migration::data::{enum_type::written_name, runtime_call, text, texts};

/// Creates the enum `name` with `values`, through Runique: its type, unless
/// it is there already. Written for an engine that keeps an enum as an
/// object of its own; which one runs it is read when the migration runs.
pub(crate) fn write(name: &str, values: &[String]) -> String {
    runtime_call(
        "create_enum_type",
        &[text(&written_name(name)), texts(values)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_type_is_created_under_its_lowercase_name_with_its_values_as_given() {
        assert_eq!(
            write("Genre", &["Roman".into(), "Essai".into()]),
            "        runique_cli::migration::runtime::create_enum_type(manager, \"genre\", &[\"Roman\", \"Essai\"]).await?;\n\n"
        );
    }
}
