/// `renames` (former name, name) in the order they can run one after the
/// other: a name is given once the thing that had it has left it. In a
/// circle no name is free: one of its members waits under the name
/// `provisional` gives.
pub(crate) fn rename_steps(
    renames: &[(String, String)],
    mut provisional: impl FnMut() -> String,
) -> Vec<(String, String)> {
    let mut left = renames.to_vec();
    left.sort_by(|a, b| a.1.cmp(&b.1));
    let mut steps = Vec::with_capacity(left.len());
    while !left.is_empty() {
        let free = left
            .iter()
            .position(|(_, to)| !left.iter().any(|(from, _)| from == to));
        match free {
            Some(at) => steps.push(left.remove(at)),
            None => {
                let name = provisional();
                steps.push((left[0].0.clone(), name.clone()));
                left[0].0 = name;
            }
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(renames: &[(&str, &str)]) -> Vec<(String, String)> {
        let renames: Vec<(String, String)> = renames
            .iter()
            .map(|(from, to)| (from.to_string(), to.to_string()))
            .collect();
        let mut given = 0;
        rename_steps(&renames, || {
            given += 1;
            format!("wait_{given}")
        })
    }

    fn pairs(wanted: &[(&str, &str)]) -> Vec<(String, String)> {
        wanted
            .iter()
            .map(|(from, to)| (from.to_string(), to.to_string()))
            .collect()
    }

    #[test]
    fn renames_apart_run_by_the_name_they_give() {
        assert_eq!(
            steps(&[("a_old", "z"), ("z_old", "r")]),
            pairs(&[("z_old", "r"), ("a_old", "z")])
        );
        assert!(steps(&[]).is_empty());
    }

    #[test]
    fn a_name_is_given_once_it_is_free() {
        assert_eq!(
            steps(&[("a", "b"), ("b", "c")]),
            pairs(&[("b", "c"), ("a", "b")])
        );
    }

    #[test]
    fn a_circle_goes_through_a_provisional_name() {
        assert_eq!(
            steps(&[("a", "b"), ("b", "a")]),
            pairs(&[("b", "wait_1"), ("a", "b"), ("wait_1", "a")])
        );
        // Two circles: each has its own.
        assert_eq!(
            steps(&[("a", "b"), ("b", "a"), ("c", "d"), ("d", "c")]),
            pairs(&[
                ("b", "wait_1"),
                ("a", "b"),
                ("wait_1", "a"),
                ("d", "wait_2"),
                ("c", "d"),
                ("wait_2", "c"),
            ])
        );
    }
}
