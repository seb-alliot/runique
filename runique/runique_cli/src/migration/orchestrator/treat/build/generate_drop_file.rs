use super::*;

/// The migration that drops a table: the mirror of its creation. `up` takes
/// the table away (`IF EXISTS`: a table already gone must not fail the run),
/// after the keys that still point to it from tables dropped later, then the
/// enum types nothing uses any more (`enums`, those that go with the table).
/// `down` creates it again from what `deleted` holds, its snapshot: the
/// table comes back, empty.
pub fn generate_drop_file(
    deleted: &DeleteTable,
    enums: &[DeleteEnumType],
    keys: &CycleKeys<'_>,
) -> String {
    let (create, drop) = create_bodies(&deleted.table, keys, enums, true);
    migration_file(&drop, &create)
}
