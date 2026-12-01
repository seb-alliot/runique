use super::{fk_index_column, unless_mysql_fk};
use crate::migration::types::ParsedIndex;

/// `statement`, which creates or drops `index` on `table`, as it is written.
/// `guard_for`: the table name the index was named for, the one it has, had
/// or will have. A foreign key's own index of that table is wrapped in the
/// MySQL check of `unless_mysql_fk`. `None` for a snapshot, which
/// `parser/seaorm.rs` reads back as plain statements.
pub(super) fn guarded(
    table: &str,
    guard_for: Option<&str>,
    index: &ParsedIndex,
    statement: String,
) -> String {
    let mut out = match guard_for.and_then(|named_for| fk_index_column(named_for, index)) {
        Some(column) => unless_mysql_fk(table, column, &statement),
        None => statement,
    };
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index::sample_index;

    // The own index of the key of `books`, written for `library`.
    #[test]
    fn a_keys_own_index_is_wrapped_in_the_mysql_check() {
        let index_of_key = sample_index("idx_books_author_id", "author_id");

        let out = guarded(
            "library",
            Some("books"),
            &index_of_key,
            "STATEMENT\n".into(),
        );

        assert_eq!(
            out,
            format!(
                "{}\n",
                unless_mysql_fk("library", "author_id", "STATEMENT\n")
            )
        );
        assert!(out.contains("backs_fk"), "{out}");
    }

    // A snapshot has no table to guard for: even a key's own index is bare.
    #[test]
    fn any_other_index_and_any_index_of_a_snapshot_is_the_bare_statement() {
        let other = sample_index("idx_books_by_title", "title");
        assert_eq!(
            guarded("library", Some("books"), &other, "STATEMENT\n".into()),
            "STATEMENT\n\n"
        );
        let index_of_key = sample_index("idx_books_author_id", "author_id");
        assert_eq!(
            guarded("library", None, &index_of_key, "STATEMENT\n".into()),
            "STATEMENT\n\n"
        );
    }
}
