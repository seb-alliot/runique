use super::*;

/// The two bodies around a table: what creates it, and what takes it away.
/// `drop_if_exists`: the file is the one that drops the table.
pub(super) fn create_bodies(
    schema: &ParsedSchema,
    keys: &CycleKeys<'_>,
    drop_if_exists: bool,
) -> (String, String) {
    let table = schema.table_name.as_str();
    // A table that is created finds its enums there: each has its own
    // migration, earlier in the run. A table that is dropped takes with it
    // the enums nothing uses any more, and its way back brings them again.
    let enums = if drop_if_exists {
        enum_types(&schema.columns)
    } else {
        Vec::new()
    };

    let mut creating = BuilderPlan::for_every_engine();
    for (name, values) in &enums {
        creating.create_enum_type(name, values);
    }
    creating.create_table(schema, &keys.forward, File::Migration);
    for index in &schema.indexes {
        creating.create_index(table, table, index, File::Migration);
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
    for (name, values) in &enums {
        dropping.delete_enum_type(name, values);
    }

    (
        format!("{}        Ok(())\n", creating.up()),
        format!("{}        Ok(())\n", dropping.up()),
    )
}
