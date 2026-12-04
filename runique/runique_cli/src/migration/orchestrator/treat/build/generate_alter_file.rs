use super::*;

/// Generates a standalone `ALTER TABLE` migration file for the table
/// `table`, from the couples of that table the four variants answered, each
/// answer narrowed by `of_table` (renames, add/drop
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
    if !(created.keys().is_empty() && deleted.keys().is_empty()) {
        plan.guard(key_changes_guard(table));
    }
    plan.build()
}
