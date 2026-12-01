use crate::migration::{
    data::index::{create, delete},
    types::ParsedIndex,
};

/// No engine renames an index the same way, so the index is created under
/// its new name, then dropped under the old one. In that order: MySQL
/// refuses to drop the last index a foreign key relies on.
///
/// `from` and `to`: the index, and the table name it was named for (see
/// `guarded`).
pub(crate) fn write(table: &str, from: (&ParsedIndex, &str), to: (&ParsedIndex, &str)) -> String {
    let mut out = create::write(table, Some(to.1), to.0);
    out.push_str(&delete::write(table, Some(from.1), from.0));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index::sample_index;

    #[test]
    fn the_new_index_is_created_before_the_old_one_is_dropped() {
        let (old, new) = (sample_index("idx_old", "a"), sample_index("idx_new", "a"));
        let written = write("books", (&old, "books"), (&new, "books"));
        assert_eq!(
            written,
            format!(
                "{}{}",
                create::write("books", Some("books"), &new),
                delete::write("books", Some("books"), &old)
            )
        );
    }
}
