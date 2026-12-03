//! The keys of a cycle between tables dropped together.
use crate::migration::{orchestrator::CycleKeys, types::ParsedSchema, utils};
use std::collections::HashMap;

/// For each dropped table, the foreign keys of an FK cycle: no order works,
/// so the keys still pointing to a table are removed before it (`closing`).
/// `dropped` are the tables dropped together, in the order they go: the
/// keys are worked out on the creation order, that order read backwards,
/// which is the order the `down`s run in.
pub(crate) fn cycle_keys<'a>(dropped: &[&'a ParsedSchema]) -> HashMap<&'a str, CycleKeys<'a>> {
    let creation: Vec<&'a ParsedSchema> = dropped.iter().rev().copied().collect();
    utils::cycle_keys(&creation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{data::key::sample_key, types::ParsedFk};

    fn table(name: &str, target: &str) -> ParsedSchema {
        ParsedSchema {
            table_name: name.into(),
            foreign_keys: vec![ParsedFk {
                to_table: target.into(),
                ..sample_key()
            }],
            ..ParsedSchema::default()
        }
    }

    // Created `a` then `b`, dropped `b` then `a`: the key of `a` to `b` is
    // the one that closes on `b`, as on the creation order.
    #[test]
    fn the_keys_are_worked_out_on_the_drop_order_read_backwards() {
        let (a, b) = (table("a", "b"), table("b", "a"));
        let keys = cycle_keys(&[&b, &a]);
        assert_eq!(keys["b"].closing.len(), 1);
        assert_eq!(keys["b"].closing[0].0, "a");
        assert_eq!(keys["a"].forward.len(), 1);
        assert!(keys["a"].closing.is_empty() && keys["b"].forward.is_empty());
    }
}
