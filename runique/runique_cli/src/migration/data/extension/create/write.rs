use crate::migration::data::{runtime_call, text};

/// Creates the extension `name`, through Runique, unless the database has it.
pub(crate) fn write(name: &str) -> String {
    runtime_call("create_extension", &[text(name)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extension_is_created_by_its_name() {
        assert_eq!(
            write("pg_trgm"),
            "        runique_cli::migration::runtime::create_extension(manager, \"pg_trgm\").await?;\n\n"
        );
    }
}
