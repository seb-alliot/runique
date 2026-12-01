use crate::migration::types::ParsedIndex;

/// The column of a foreign key's own index (`idx_{table}_{column}`, one column,
/// not unique) — what `to_schema` adds for every `belongs_to`.
pub(super) fn fk_index_column<'a>(table: &str, idx: &'a ParsedIndex) -> Option<&'a str> {
    match idx.columns.as_slice() {
        [col] if !idx.unique && idx.name == format!("idx_{table}_{col}") => Some(col),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(name: &str, columns: &[&str], unique: bool) -> ParsedIndex {
        ParsedIndex {
            name: name.into(),
            columns: columns.iter().map(|c| c.to_string()).collect(),
            unique,
        }
    }

    #[test]
    fn the_own_index_of_a_key_gives_its_column() {
        let idx = index("idx_books_author_id", &["author_id"], false);
        assert_eq!(fk_index_column("books", &idx), Some("author_id"));
    }

    #[test]
    fn a_unique_index_is_not_a_keys_own_index() {
        let idx = index("idx_books_author_id", &["author_id"], true);
        assert_eq!(fk_index_column("books", &idx), None);
    }

    #[test]
    fn an_index_named_for_another_table_or_column_is_not_a_keys_own_index() {
        let idx = index("idx_books_author_id", &["author_id"], false);
        assert_eq!(fk_index_column("library", &idx), None);
        let idx = index("idx_books_title", &["author_id"], false);
        assert_eq!(fk_index_column("books", &idx), None);
    }

    #[test]
    fn an_index_of_several_columns_or_none_is_not_a_keys_own_index() {
        let two = index("idx_books_a", &["a", "b"], false);
        assert_eq!(fk_index_column("books", &two), None);
        let none = index("idx_books_", &[], false);
        assert_eq!(fk_index_column("books", &none), None);
    }
}
