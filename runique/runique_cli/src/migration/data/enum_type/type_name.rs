/// The name of an enum's type in the database: lowercased, wherever it is
/// named, in a migration as in what the migration runs.
pub(crate) fn type_name(name: &str) -> String {
    name.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_type_is_named_in_lowercase() {
        assert_eq!(type_name("BookGenre"), "bookgenre");
        assert_eq!(type_name("genre"), "genre");
    }
}
