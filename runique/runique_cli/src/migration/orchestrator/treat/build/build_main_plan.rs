use super::*;
use crate::migration::data::table::rename::renamed_table_line;

/// Adds the main-model migration files/modules to the plan, in the order
/// the sort gave (`sorted`): the tables renamed, each with the file that
/// changes it; the tables created, each with the file that creates it; then
/// the tables that stay and change. What changes in a table is what the
/// variants answered about it (`diff`). A file takes the name the list of
/// the run gives it (`files`). No snapshot: `migration up` writes it once
/// the migration is applied.
pub(crate) fn build_main_plan(
    plan: &mut Plan,
    sorted: &SortOrder,
    diff: &Diff,
    files: &[RunFile],
    migrations_path: &str,
) {
    let alter_file = |table: &str| {
        generate_alter_file(
            table,
            &diff.rename,
            &diff.create,
            &diff.update,
            &diff.delete,
        )
    };
    let module_of_table = |table: &str| module_of(files, Stage::Tables, ModuleTarget::Table(table));
    for rename in &sorted.renamed {
        let Some(module) = module_of_table(&rename.to) else {
            continue;
        };
        plan.files.push((
            seaorm_enum_file_path(migrations_path, module),
            // What `migration up` reads to take the former snapshot away.
            format!(
                "{}{}",
                renamed_table_line(&rename.from),
                alter_file(&rename.to)
            ),
        ));
        plan.lib_modules.push(module.to_string());
    }

    // The keys of a cycle are worked out on the order the tables are
    // created in.
    let schemas: Vec<&ParsedSchema> = sorted
        .created
        .iter()
        .map(|created| &created.table)
        .collect();
    let cycle_keys = cycle_keys(&schemas);
    let no_cycle = CycleKeys::default();
    for created in &sorted.created {
        let table = created.table.table_name.as_str();
        let Some(module) = module_of_table(table) else {
            continue;
        };
        let keys = cycle_keys.get(table).unwrap_or(&no_cycle);
        plan.files.push((
            seaorm_enum_file_path(migrations_path, module),
            generate_create_file_in_cycle(created, keys),
        ));
        plan.lib_modules.push(module.to_string());
    }

    for table in &sorted.existing {
        let Some(module) = module_of_table(table) else {
            continue;
        };
        plan.files.push((
            seaorm_enum_file_path(migrations_path, module),
            alter_file(table),
        ));
        plan.lib_modules.push(module.to_string());
    }
}
