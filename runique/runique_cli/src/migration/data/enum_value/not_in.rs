/// The values of `values` that `other` doesn't hold and that are no side of
/// a rename (`renamed` says which are), in the order of `values`.
pub(super) fn not_in(
    values: &[String],
    other: &[String],
    renamed: impl Fn(&String) -> bool,
) -> Vec<String> {
    values
        .iter()
        .filter(|&value| !other.contains(value))
        .filter(|&value| !renamed(value))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(of: &[&str]) -> Vec<String> {
        of.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn a_value_is_missing_when_the_other_side_lacks_it_and_no_rename_names_it() {
        let ours = values(&["a", "b", "c"]);
        let theirs = values(&["a"]);

        assert_eq!(not_in(&ours, &theirs, |_| false), values(&["b", "c"]));
        assert_eq!(not_in(&ours, &theirs, |value| value == "b"), values(&["c"]));
        assert!(not_in(&ours, &ours, |_| false).is_empty());
    }
}
