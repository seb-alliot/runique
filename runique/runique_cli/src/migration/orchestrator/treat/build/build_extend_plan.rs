use super::*;

/// Adds the extend!{} migration files/modules to the plan: one per extended
/// framework table of `tables`, from what the variants answered about it
/// (`diff`). No snapshot: `migration up` writes it once the migration is
/// applied.
pub(crate) fn build_extend_plan(
    plan: &mut Plan,
    tables: &[String],
    diff: &Diff,
    migrations_path: &str,
    timestamp: &str,
) {
    for table in tables {
        plan.files.push((
            seaorm_extend_file_path(migrations_path, timestamp, table),
            generate_alter_file(
                table,
                &diff.rename,
                &diff.create,
                &diff.update,
                &diff.delete,
            ),
        ));
        plan.lib_modules
            .push(seaorm_extend_module_name(timestamp, table));
    }
}
