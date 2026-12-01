/// What a migration asks its connection to tell SQLite from the others.
pub(crate) const NOT_SQLITE: &str =
    "manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite";

/// `body`, run on every engine but SQLite.
pub(crate) fn unless_sqlite(body: &str) -> String {
    format!("        if {NOT_SQLITE} {{\n{body}        }}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_is_put_under_the_question_asked_to_the_connection() {
        assert_eq!(
            unless_sqlite("            BODY\n"),
            "        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {\n            BODY\n        }\n"
        );
    }
}
