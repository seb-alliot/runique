//! The keys of a cycle between tables created together.
use std::collections::HashMap;

use crate::migration::{orchestrator::CycleKeys, types::ParsedSchema, utils};

/// For each new table, the foreign keys of an FK cycle: keys to a new table
/// created later in this batch (`forward`), and keys pointing to it from a
/// table created earlier (`closing`). `created` are the tables created
/// together, in creation order.
pub fn cycle_keys(created: &[&ParsedSchema]) -> HashMap<String, CycleKeys> {
    utils::cycle_keys(created)
}
