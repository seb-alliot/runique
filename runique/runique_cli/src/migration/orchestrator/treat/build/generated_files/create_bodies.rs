use crate::migration::orchestrator::treat::build::*;

/// The two bodies around a table: what creates it, and what takes it away.
/// `renamed`: the renames the run does before. `drop_if_exists`: the file is
/// the one that drops the table.
pub(in crate::migration::orchestrator::treat::build) fn create_bodies(
    schema: &ParsedSchema,
    keys: &CycleKeys,
    renamed: &[RenameTable],
    drop_if_exists: bool,
) -> (String, String) {
    let table = schema.table_name.as_str();
    // A table finds its enums there: each has its own migration.
    let mut creating = BuilderPlan::for_every_engine();
    for extension in &schema.extensions {
        creating.create_extension(extension);
    }
    creating.create_table(schema, &keys.forward, renamed, File::Migration);
    for index in &schema.indexes {
        creating.create_index(table, index, File::Migration);
    }
    if !keys.closing.is_empty() {
        creating.create_cycle_keys(&keys.closing);
    }

    // No explicit drop_index here: DROP TABLE already removes every index defined on it,
    // and dropping one by name first fails on MySQL when it's still backing an
    // active FK constraint (error 1553) — the FK's own drop only happens implicitly with
    // the table, never explicitly before this point in a CREATE-table migration's down().
    let mut dropping = BuilderPlan::for_every_engine();
    if !keys.closing.is_empty() {
        dropping.delete_cycle_keys(&keys.closing);
    }
    dropping.delete_table(table, drop_if_exists);

    (
        format!("{}        Ok(())\n", creating.up()),
        format!("{}        Ok(())\n", dropping.up()),
    )
}
