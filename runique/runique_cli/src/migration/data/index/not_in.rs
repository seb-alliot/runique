use std::collections::HashSet;

use crate::migration::types::ParsedIndex;

/// The indexes of `indexes` that `other` doesn't hold, in their order.
/// Indexes are told apart by name: the name of an index holds its columns
/// and whether it is unique, so any change gives it another.
pub(super) fn not_in(indexes: &[ParsedIndex], other: &[ParsedIndex]) -> Vec<ParsedIndex> {
    let known: HashSet<&str> = other.iter().map(|i| i.name.as_str()).collect();
    indexes
        .iter()
        .filter(|i| !known.contains(i.name.as_str()))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index::sample_index;

    #[test]
    fn an_index_is_missing_when_no_index_of_the_other_side_has_its_name() {
        let (a, b) = (sample_index("idx_a", "a"), sample_index("idx_b", "b"));
        // Same name, other columns: the name alone tells them apart.
        let a_elsewhere = sample_index("idx_a", "z");

        assert_eq!(
            not_in(&[a.clone(), b.clone()], &[a_elsewhere]),
            std::slice::from_ref(&b)
        );
        assert_eq!(not_in(&[a.clone(), b.clone()], &[]), [a, b]);
    }
}
