use super::*;

/// The CREATE file of a table, with the keys of an FK cycle placed per engine.
pub fn generate_create_file_in_cycle(schema: &ParsedSchema, keys: &CycleKeys<'_>) -> String {
    let (up, down) = create_bodies(schema, keys, false);
    migration_file(&up, &down)
}
