//! An index dropped.
use crate::migration::{
    steps::generate::constraints::{fk_index_column, unless_mysql_fk},
    types::ParsedIndex,
};

/// `guard_for`: as for the creation of an index (`create::index`).
pub(crate) fn index(table: &str, guard_for: Option<&str>, index: &ParsedIndex) -> String {
    let stmt = format!(
        "        manager\n            .drop_index(Index::drop().name(\"{name}\").table(Alias::new(\"{table}\")).to_owned())\n            .await?;\n",
        name = index.name,
        table = table
    );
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

    fn bare(name: &str) -> String {
        format!(
            "        manager\n            .drop_index(Index::drop().name(\"{name}\").table(Alias::new(\"library\")).to_owned())\n            .await?;\n"
        )
    }

    #[test]
    fn a_keys_own_index_is_dropped_inside_the_mysql_check() {
        let index_of_key = idx("idx_books_author_id", "author_id");

        let out = index("library", Some("books"), &index_of_key);

        assert_eq!(
            out,
            format!(
                "{}\n",
                unless_mysql_fk("library", "author_id", &bare("idx_books_author_id"))
            )
        );
        assert!(out.contains("backs_fk"), "{out}");
    }

    #[test]
    fn any_other_index_is_dropped_bare() {
        let other = idx("idx_books_by_title", "title");
        assert_eq!(
            index("library", Some("books"), &other),
            format!("{}\n", bare("idx_books_by_title"))
        );
        let index_of_key = idx("idx_books_author_id", "author_id");
        assert_eq!(
            index("library", None, &index_of_key),
            format!("{}\n", bare("idx_books_author_id"))
        );
    }
}
