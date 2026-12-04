use crate::migration::types::ParsedIndex;

/// What makes an index the same index: its name, which holds its columns
/// and whether it is unique, so any change gives it another.
pub(super) fn index_identity(index: &ParsedIndex) -> String {
    index.name.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{data::index::sample_index, utils::not_in};

    #[test]
    fn an_index_is_missing_when_no_index_of_the_other_side_has_its_name() {
        let (a, b) = (sample_index("idx_a", "a"), sample_index("idx_b", "b"));
        // Same name, other columns: the name alone tells them apart.
        let a_elsewhere = sample_index("idx_a", "z");

        assert_eq!(
            not_in(&[a.clone(), b.clone()], &[a_elsewhere], index_identity),
            std::slice::from_ref(&b)
        );
        assert_eq!(not_in(&[a.clone(), b.clone()], &[], index_identity), [a, b]);
    }
}
