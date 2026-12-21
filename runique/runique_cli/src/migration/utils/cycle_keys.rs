use std::collections::{HashMap, HashSet};

use crate::migration::{orchestrator::CycleKeys, types::ParsedSchema};

/// For each table of `tables`, tables created together in creation order,
/// the foreign keys of an FK cycle: keys to a table created later
/// (`forward`), and keys pointing to it from a table created earlier
/// (`closing`). A key of a table to columns of its own that only an index
/// makes unique is both: the index comes after the table. One function for the tables a run creates and for those it
/// drops, which are worked out on the same order.
pub(crate) fn cycle_keys(tables: &[&ParsedSchema]) -> HashMap<String, CycleKeys> {
    let together: HashSet<&str> = tables
        .iter()
        .map(|schema| schema.table_name.as_str())
        .collect();
    let mut done: HashSet<&str> = HashSet::new();
    let mut keys: HashMap<String, CycleKeys> = HashMap::new();
    for &schema in tables {
        let table = schema.table_name.as_str();
        for fk in &schema.foreign_keys {
            let target = fk.to_table.as_str();
            let waits = match target == table {
                true => {
                    fk.has_several_columns()
                        && !schema
                            .key_columns
                            .iter()
                            .map(String::as_str)
                            .eq(fk.to_columns())
                }
                false => together.contains(target) && !done.contains(target),
            };
            if waits {
                keys.entry(table.to_string())
                    .or_default()
                    .forward
                    .push(fk.clone());
                if let Some(target) = tables
                    .iter()
                    .copied()
                    .find(|schema| schema.table_name == target)
                {
                    keys.entry(target.table_name.clone())
                        .or_default()
                        .closing
                        .push((table.to_string(), fk.clone()));
                }
            }
        }
        done.insert(table);
    }
    keys
}
