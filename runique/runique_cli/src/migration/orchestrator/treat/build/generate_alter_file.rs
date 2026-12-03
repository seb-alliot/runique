use super::*;

/// Generates a standalone `ALTER TABLE` migration file for the table
/// `table`, from what the four variants answered about it (renames, add/drop
/// columns, FKs, indexes, enum transitions, etc.), each op emitted in
/// dependency-safe order in both `up` and `down`.
pub fn generate_alter_file(
    table: &str,
    renamed: &RenameAnswer,
    created: &CreateAnswer,
    updated: &UpdateAnswer,
    deleted: &DeleteAnswer,
) -> String {
    let mut plan = alter_plan(table, renamed, created, updated, deleted);
    // Before anything else: an engine that can't change the keys of an
    // existing table stops here, the table untouched.
    if created.keys().iter().any(|found| found.table == table)
        || deleted.keys().iter().any(|found| found.table == table)
    {
        plan.guard(key_changes_guard(table));
    }
    plan.build()
}
