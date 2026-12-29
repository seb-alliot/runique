use crate::migration::orchestrator::treat::build::*;

/// The migration that drops a table: the mirror of its creation. `up` takes
/// the table away (`IF EXISTS`: a table already gone must not fail the run),
/// after the keys that still point to it from tables dropped later. `down`
/// creates it again from what `deleted` holds, its snapshot: the table comes
/// back, empty, its keys pointing to the tables the run `renamed` by the name
/// they have then.
pub fn generate_drop_file(
    deleted: &DeleteTable,
    keys: &CycleKeys,
    renamed: &[RenameTable],
) -> String {
    let (create, drop) = create_bodies(&deleted.table, keys, renamed, true);
    migration_file(&drop, &create)
}
