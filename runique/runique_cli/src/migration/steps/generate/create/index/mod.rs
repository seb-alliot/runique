//! An index created.
mod statement;

use crate::migration::{
    steps::generate::constraints::{fk_index_column, unless_mysql_fk},
    types::ParsedIndex,
};

/// `guard_for`: the table name the index was named for, the one it has, had
/// or will have. A foreign key's own index of that table is wrapped in the
/// MySQL check of [`unless_mysql_fk`]. `None` for a snapshot, which
/// `parser/seaorm.rs` reads back as plain statements.
pub(crate) fn index(table: &str, guard_for: Option<&str>, index: &ParsedIndex) -> String {
    let stmt = statement::statement(table, &index.name, &index.columns, index.unique);
    let mut out = match guard_for.and_then(|named_for| fk_index_column(named_for, index)) {
        Some(column) => unless_mysql_fk(table, column, &stmt),
        None => stmt,
    };
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idx(name: &str, column: &str) -> ParsedIndex {
        ParsedIndex {
            name: name.into(),
            columns: vec![column.into()],
            unique: false,
        }
    }

    // The own index of the key of `books`, written for `library`.
    #[test]
    fn a_keys_own_index_is_wrapped_in_the_mysql_check() {
        let index_of_key = idx("idx_books_author_id", "author_id");
        let plain =
            statement::statement("library", &index_of_key.name, &index_of_key.columns, false);

        let out = index("library", Some("books"), &index_of_key);

        assert_eq!(
            out,
            format!("{}\n", unless_mysql_fk("library", "author_id", &plain))
        );
        assert!(out.contains("backs_fk"), "{out}");
    }

    #[test]
    fn any_other_index_is_the_bare_statement() {
        let other = idx("idx_books_by_title", "title");
        let plain = format!(
            "{}\n",
            statement::statement("library", &other.name, &other.columns, false)
        );

        assert_eq!(index("library", Some("books"), &other), plain);
        // A snapshot has no table to guard for: even a key's own index is bare.
        let index_of_key = idx("idx_books_author_id", "author_id");
        assert_eq!(
            index("library", None, &index_of_key),
            format!(
                "{}\n",
                statement::statement("library", &index_of_key.name, &index_of_key.columns, false)
            )
        );
    }
}
