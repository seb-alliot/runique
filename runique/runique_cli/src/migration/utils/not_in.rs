use std::{collections::HashSet, hash::Hash};

/// The items of `items` that `other` doesn't hold, in their order, told
/// apart by `identity`: what makes an item of their type the same item.
pub(crate) fn not_in<T: Clone, K: Eq + Hash>(
    items: &[T],
    other: &[T],
    identity: impl Fn(&T) -> K,
) -> Vec<T> {
    let known: HashSet<K> = other.iter().map(&identity).collect();
    items
        .iter()
        .filter(|item| !known.contains(&identity(item)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_is_missing_when_no_item_of_the_other_side_has_its_identity() {
        let first_letter = |word: &&str| word.chars().next();
        // Same identity, other text: the identity alone tells them apart.
        assert_eq!(
            not_in(&["apple", "bread"], &["ant"], first_letter),
            ["bread"]
        );
        assert_eq!(
            not_in(&["apple", "bread"], &[], first_letter),
            ["apple", "bread"]
        );
        assert!(not_in(&["apple"], &["apple"], first_letter).is_empty());
    }
}
