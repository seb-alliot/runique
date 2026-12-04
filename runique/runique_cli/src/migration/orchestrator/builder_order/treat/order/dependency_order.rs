use std::collections::{BTreeMap, BTreeSet};

/// The names of tables created together, in the order their keys ask for:
/// a table comes after the ones it references, ties broken by name so the
/// order never depends on a hash map. A cycle is broken at its smallest
/// name. `tables`: the name of each table, and the tables its keys point
/// to; a key to itself, or to a table that is not among them, asks for no
/// order.
pub(super) fn dependency_order(tables: &[(&str, Vec<&str>)]) -> Vec<String> {
    // waits_for[A] = the tables A references that are not placed yet
    let mut waits_for: BTreeMap<&str, BTreeSet<&str>> = tables
        .iter()
        .map(|(table, _)| (*table, BTreeSet::new()))
        .collect();
    for (table, targets) in tables {
        for target in targets {
            if target != table && waits_for.contains_key(*target) {
                waits_for.entry(*table).or_default().insert(*target);
            }
        }
    }

    let mut order: Vec<String> = Vec::with_capacity(waits_for.len());
    while !waits_for.is_empty() {
        let next = waits_for
            .iter()
            .find(|(_, targets)| targets.is_empty())
            .or_else(|| waits_for.iter().next())
            .map(|(table, _)| *table)
            .expect("waits_for is not empty");
        waits_for.remove(next);
        for targets in waits_for.values_mut() {
            targets.remove(next);
        }
        order.push(next.to_string());
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_comes_after_the_ones_it_references() {
        assert_eq!(
            dependency_order(&[("a", vec!["b"]), ("b", vec!["c"]), ("c", vec![])]),
            ["c", "b", "a"]
        );
    }

    #[test]
    fn tables_that_wait_for_nothing_go_by_name() {
        assert_eq!(
            dependency_order(&[("zeta", vec![]), ("alpha", vec![])]),
            ["alpha", "zeta"]
        );
    }

    #[test]
    fn a_key_to_itself_or_to_a_table_outside_asks_for_no_order() {
        assert_eq!(
            dependency_order(&[("b", vec!["kept"]), ("a", vec!["a"])]),
            ["a", "b"]
        );
    }

    #[test]
    fn a_cycle_is_broken_at_its_smallest_name() {
        assert_eq!(
            dependency_order(&[("b", vec!["a"]), ("a", vec!["b"])]),
            ["a", "b"]
        );
    }

    #[test]
    fn no_table_gives_no_order() {
        assert!(dependency_order(&[]).is_empty());
    }
}
