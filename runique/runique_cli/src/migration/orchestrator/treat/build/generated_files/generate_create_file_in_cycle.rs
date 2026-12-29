use crate::migration::orchestrator::treat::build::*;

/// The CREATE file of the table `created` holds, with the keys of an FK
/// cycle placed per engine.
pub fn generate_create_file_in_cycle(created: &CreateTable, keys: &CycleKeys) -> String {
    let (up, down) = create_bodies(&created.table, keys, &[], false);
    migration_file(&up, &down)
}
