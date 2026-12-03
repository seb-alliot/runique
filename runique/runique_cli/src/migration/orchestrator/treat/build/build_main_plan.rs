use super::*;
use crate::migration::data::table::rename::renamed_table_line;

/// Adds the main-model migration files/modules to the plan, in the order
/// the sort gave: the tables `renamed`, each with the file that changes it;
/// the tables `created`, each with the file that creates it; then the
/// tables that stay and change (`existing`). What changes in a table is
/// what the variants answered about it (`diff`). No snapshot:
/// `migration up` writes it once the migration is applied.
pub(crate) fn build_main_plan(
    plan: &mut Plan,
    renamed: &[RenameTable],
    created: &[CreateTable],
    existing: &[String],
    diff: &Diff,
    migrations_path: &str,
    timestamp: &str,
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
    for rename in renamed {
        plan.files.push((
            seaorm_alter_file_path(migrations_path, timestamp, &rename.to),
            // What `migration up` reads to take the former snapshot away.
            format!(
                "{}{}",
                renamed_table_line(&rename.from),
                alter_file(&rename.to)
            ),
        ));
        plan.lib_modules
            .push(seaorm_alter_module_name(timestamp, &rename.to));
    }

    // The keys of a cycle are worked out on the order the tables are
    // created in.
    let schemas: Vec<&ParsedSchema> = created.iter().map(|created| &created.table).collect();
    let cycle_keys = cycle_keys(&schemas);
    let no_cycle = CycleKeys::default();
    for created in created {
        let table = created.table.table_name.as_str();
        let keys = cycle_keys.get(table).unwrap_or(&no_cycle);
        plan.files.push((
            seaorm_create_file_path(migrations_path, timestamp, table),
            generate_create_file_in_cycle(created, keys),
        ));
        plan.lib_modules
            .push(seaorm_create_module_name(timestamp, table));
    }

    for table in existing {
        plan.files.push((
            seaorm_alter_file_path(migrations_path, timestamp, table),
            alter_file(table),
        ));
        plan.lib_modules
            .push(seaorm_alter_module_name(timestamp, table));
    }
}
