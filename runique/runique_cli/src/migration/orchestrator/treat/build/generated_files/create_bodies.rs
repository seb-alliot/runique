use crate::migration::orchestrator::treat::build::{
    instruction::{Create, Delete},
    *,
};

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
    let mut creating = BuilderPlan::new();
    for extension in &schema.extensions {
        creating.case(Create::Extension {
            name: extension.clone(),
        });
    }
    creating.case(Create::Table {
        schema: schema.clone(),
        forward: keys.forward.clone(),
        renamed: renamed.to_vec(),
        file: File::Migration,
    });
    for index in &schema.indexes {
        creating.case(Create::Index {
            table: table.to_string(),
            index: index.clone(),
            file: File::Migration,
        });
    }
    if !keys.closing.is_empty() {
        creating.case(Create::CycleKeys {
            keys: keys.closing.clone(),
        });
    }

    // No explicit drop_index here: DROP TABLE already removes every index defined on it,
    // and dropping one by name first fails on MySQL when it's still backing an
    // active FK constraint (error 1553) — the FK's own drop only happens implicitly with
    // the table, never explicitly before this point in a CREATE-table migration's down().
    let mut dropping = BuilderPlan::new();
    if !keys.closing.is_empty() {
        dropping.case(Delete::CycleKeys {
            keys: keys.closing.clone(),
        });
    }
    dropping.case(Delete::Table {
        name: table.to_string(),
        if_exists: drop_if_exists,
    });

    (
        format!("{}        Ok(())\n", creating.up()),
        format!("{}        Ok(())\n", dropping.up()),
    )
}
