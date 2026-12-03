use super::*;
use crate::migration::data::key;

/// Adds one migration per table to drop, after everything else of the plan,
/// in the order the sort gave (`tables`): the tables that reference go
/// before the ones they reference, and in a cycle of keys the key still
/// pointing to a table is removed before it. `enums` are the enum types
/// that go with the tables, as the variant `delete` found them. A file
/// takes the name the list of the run gives it (`files`). The snapshot
/// stays: `migration up` removes it once the drop is applied.
pub(crate) fn build_drop_plan(
    plan: &mut Plan,
    tables: &[DeleteTable],
    enums: &[DeleteEnumType],
    files: &[RunFile],
    migrations_path: &str,
) {
    let schemas: Vec<&ParsedSchema> = tables.iter().map(|deleted| &deleted.table).collect();
    let cycle_keys = key::delete::place::cycle_keys(&schemas);
    let no_cycle = CycleKeys::default();
    for deleted in tables {
        let table = deleted.table.table_name.as_str();
        let Some(module) = module_of(files, Stage::DropTables, ModuleTarget::Table(table)) else {
            continue;
        };
        let keys = cycle_keys.get(table).unwrap_or(&no_cycle);
        plan.files.push((
            seaorm_enum_file_path(migrations_path, module),
            generate_drop_file(deleted, &enum_types(&deleted.table, enums), keys),
        ));
        plan.lib_modules.push(module.to_string());
    }
}
