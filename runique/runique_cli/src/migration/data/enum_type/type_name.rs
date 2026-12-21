//! How the type of an enum is named. As in PostgreSQL, a name in quotes is
//! the exact one, given with `as "Name"`; without them, it is in lowercase.

/// The name of an enum's type in the database, whatever form `name` has.
pub(crate) fn type_name(name: &str) -> String {
    match name
        .strip_prefix('"')
        .and_then(|name| name.strip_suffix('"'))
    {
        Some(exact) => exact.to_string(),
        None => name.to_lowercase(),
    }
}

/// `exact`, the name the database has, as a definition gives it: in quotes
/// when it has an upper case, which PostgreSQL would lower otherwise.
pub(crate) fn quoted_name(exact: &str) -> String {
    if exact == exact.to_lowercase() {
        exact.to_string()
    } else {
        format!("\"{exact}\"")
    }
}

/// `name` as a migration writes it, the same for every form the name has.
pub(crate) fn written_name(name: &str) -> String {
    quoted_name(&type_name(name))
}

/// What the files of the enum are named after: always in lowercase, so that
/// they are the same ones under Windows and macOS.
pub(crate) fn file_name(name: &str) -> String {
    type_name(name).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_keeps_its_upper_case_only_in_quotes() {
        for (name, in_database, written, file) in [
            ("BookGenre", "bookgenre", "bookgenre", "bookgenre"),
            ("genre", "genre", "genre", "genre"),
            ("\"genre\"", "genre", "genre", "genre"),
            ("\"BookGenre\"", "BookGenre", "\"BookGenre\"", "bookgenre"),
        ] {
            assert_eq!(type_name(name), in_database, "{name}");
            assert_eq!(written_name(name), written, "{name}");
            assert_eq!(written_name(&written_name(name)), written, "{name}");
            assert_eq!(file_name(name), file, "{name}");
        }
        assert_eq!(quoted_name("BookGenre"), "\"BookGenre\"");
        assert_eq!(quoted_name("genre"), "genre");
    }
}
