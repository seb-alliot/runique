use crate::migration::{
    data::index::{create, delete},
    types::ParsedIndex,
};

/// No engine renames an index the same way, so the index is created under
/// its new name, then dropped under the old one. In that order: MySQL
/// refuses to drop the last index a foreign key relies on.
pub(crate) fn write(table: &str, from: &ParsedIndex, to: &ParsedIndex) -> String {
    format!("{}{}", create::write(table, to), delete::write(table, from))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index::sample_index;

    #[test]
    fn the_new_index_is_created_before_the_old_one_is_dropped() {
        let (old, new) = (sample_index("idx_old", "a"), sample_index("idx_new", "a"));
        assert_eq!(
            write("books", &old, &new),
            format!(
                "{}{}",
                create::write("books", &new),
                delete::write("books", &old)
            )
        );
    }
}
