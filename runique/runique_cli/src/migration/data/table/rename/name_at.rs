use super::RenameTable;

/// The name the table called `table` before the run has once `steps`, the
/// first renames of the run, are done.
pub(crate) fn name_at(steps: &[RenameTable], table: &str) -> String {
    steps.iter().fold(table.to_string(), |name, step| {
        if step.from == name {
            step.to.clone()
        } else {
            name
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_is_followed_from_one_name_to_the_next() {
        let step = |from: &str, to: &str| RenameTable {
            from: from.into(),
            to: to.into(),
        };
        let steps = [step("a", "wait"), step("b", "a"), step("wait", "b")];
        let names = |table: &str| -> Vec<String> {
            (0..=steps.len())
                .map(|done| name_at(&steps[..done], table))
                .collect()
        };
        assert_eq!(names("a"), ["a", "wait", "wait", "b"]);
        assert_eq!(names("b"), ["b", "b", "a", "a"]);
        assert_eq!(names("c"), ["c", "c", "c", "c"]);
    }
}
