//! The keys of a cycle between tables created together.
use crate::migration::{orchestrator::CycleKeys, types::ParsedSchema, utils};
use std::collections::HashMap;

/// For each new table, the foreign keys of an FK cycle: keys to a new table
/// created later in this batch (`forward`), and keys pointing to it from a
/// table created earlier (`closing`). `created` are the tables created
/// together, in creation order.
pub fn cycle_keys<'a>(created: &[&'a ParsedSchema]) -> HashMap<&'a str, CycleKeys<'a>> {
    utils::cycle_keys(created)
}
