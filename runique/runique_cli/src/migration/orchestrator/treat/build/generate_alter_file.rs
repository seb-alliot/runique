use super::*;

/// Generates a standalone `ALTER TABLE` migration file from a single [`Changes`] set
/// (renames, add/drop columns, FKs, indexes, enum transitions, etc.), each op emitted
/// in dependency-safe order in both `up` and `down`.
pub fn generate_alter_file(change: &Changes) -> String {
    let mut plan = alter_plan(change);
    // Before anything else: an engine that can't change the keys of an
    // existing table stops here, the table untouched.
    if !(change.added_fks.is_empty() && change.dropped_fks.is_empty()) {
        plan.guard(key_changes_guard(&change.table_name));
    }
    plan.build()
}
