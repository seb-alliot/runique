use super::*;

/// The migration that drops a table: the mirror of its creation. `up` takes
/// the table away (`IF EXISTS`: a table already gone must not fail the run),
/// after the keys that still point to it from tables dropped later, then the
/// enum types nothing uses any more. `down` creates it again from `schema`,
/// its snapshot: the table comes back, empty.
pub fn generate_drop_file(schema: &ParsedSchema, keys: &CycleKeys<'_>) -> String {
    let (create, drop) = create_bodies(schema, keys, true);
    migration_file(&drop, &create)
}
