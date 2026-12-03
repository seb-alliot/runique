use super::*;

/// Adds the extend!{} migration files/modules to the plan: one per extended
/// framework table of `tables`, from what the variants answered about it
/// (`diff`), under the name the list of the run gives it (`files`). No
/// snapshot: `migration up` writes it once the migration is applied.
pub(crate) fn build_extend_plan(
    plan: &mut Plan,
    tables: &[String],
    diff: &Diff,
    files: &[RunFile],
    migrations_path: &str,
) {
    for table in tables {
        let Some(module) = module_of(files, Stage::Tables, ModuleTarget::Extend(table)) else {
            continue;
        };
        plan.files.push((
            seaorm_enum_file_path(migrations_path, module),
            generate_alter_file(
                table,
                &diff.rename,
                &diff.create,
                &diff.update,
                &diff.delete,
            ),
        ));
        plan.lib_modules.push(module.to_string());
    }
}
