use crate::migration::orchestrator::treat::build::*;

/// Generates the migration file for a CREATE TABLE.
pub fn generate_create_file(schema: &ParsedSchema) -> String {
    generate_create_file_in_cycle(
        &CreateTable {
            table: schema.clone(),
        },
        &CycleKeys::default(),
    )
}
