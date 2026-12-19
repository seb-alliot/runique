/// The renames of `declared` (former name, name) that hold. `had` tells the
/// names of the snapshots, `has` those of the models.
///
/// A former name is free when no model has it any more, or when another
/// rename gives it; a name is free when no snapshot has it, or when another
/// rename takes it away. One that doesn't hold leaves those that counted on
/// it, until no other goes. Once applied, or when it never matched, a
/// declaration does nothing.
pub(crate) fn valid_renames(
    declared: impl IntoIterator<Item = (String, String)>,
    had: impl Fn(&str) -> bool,
    has: impl Fn(&str) -> bool,
) -> Vec<(String, String)> {
    let mut valid: Vec<(String, String)> = declared
        .into_iter()
        .filter(|(from, to)| from != to && had(from))
        .collect();
    loop {
        let left: Vec<(String, String)> = valid
            .iter()
            .filter(|(from, to)| {
                (!has(from) || valid.iter().any(|(_, given)| given == from))
                    && (!had(to) || valid.iter().any(|(taken, _)| taken == to))
            })
            .cloned()
            .collect();
        if left.len() == valid.len() {
            return left;
        }
        valid = left;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The renames of `declared` that hold between `before` and `now`.
    fn valid(declared: &[(&str, &str)], before: &[&str], now: &[&str]) -> Vec<(String, String)> {
        valid_renames(
            declared
                .iter()
                .map(|(from, to)| (from.to_string(), to.to_string())),
            |name| before.contains(&name),
            |name| now.contains(&name),
        )
    }

    fn pairs(wanted: &[(&str, &str)]) -> Vec<(String, String)> {
        wanted
            .iter()
            .map(|(from, to)| (from.to_string(), to.to_string()))
            .collect()
    }

    #[test]
    fn a_rename_holds_when_its_two_names_are_free() {
        assert_eq!(valid(&[("a", "b")], &["a"], &["b"]), pairs(&[("a", "b")]));
        // Applied already, never there, or to itself.
        assert!(valid(&[("a", "b")], &["b"], &["b"]).is_empty());
        assert!(valid(&[("x", "b")], &["a"], &["a", "b"]).is_empty());
        assert!(valid(&[("a", "a")], &["a"], &["a"]).is_empty());
    }

    #[test]
    fn names_swapped_or_shifted_hold_together() {
        let swapped = [("a", "b"), ("b", "a")];
        assert_eq!(valid(&swapped, &["a", "b"], &["a", "b"]), pairs(&swapped));
        let shifted = [("a", "b"), ("b", "c")];
        assert_eq!(valid(&shifted, &["a", "b"], &["b", "c"]), pairs(&shifted));
    }

    // `b` says it was `a`, which a model still has: `c`, which counted on
    // `b` to leave its name, falls with it.
    #[test]
    fn a_rename_that_does_not_hold_takes_those_that_counted_on_it() {
        assert!(valid(&[("a", "b")], &["a"], &["a", "b"]).is_empty());
        assert!(valid(&[("a", "b"), ("c", "a")], &["a", "b", "c"], &["a", "b"]).is_empty());
    }
}
