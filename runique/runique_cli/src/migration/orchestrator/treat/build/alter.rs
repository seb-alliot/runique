//! The migration of a table that changes: the cases its change asks for.
use super::{builder::BuilderPlan, instruction::File};
use crate::migration::{
    builder_data::{
        create::CreateAnswer,
        delete::DeleteAnswer,
        rename::RenameAnswer,
        update::{Update, UpdateAnswer},
    },
    data::key::fk_constraint_name,
};

/// True if `body` has a line that isn't blank or a `//` comment — i.e. it actually calls `manager`.
/// A type-change diff only emits a `// Manual migration required.` comment, which is non-empty
/// text but no real statement, so a plain `is_empty()` check picks `manager` and leaves it unused.
pub(super) fn body_has_code(body: &str) -> bool {
    body.lines()
        .any(|line| !line.trim().is_empty() && !line.trim_start().starts_with("//"))
}

/// The cases a change of the table `table` asks for, among what the four
/// variants answered, in any order: where each runs and its way back are
/// the builder's to tell.
pub(super) fn alter_plan(
    table: &str,
    renamed: &RenameAnswer,
    created: &CreateAnswer,
    updated: &UpdateAnswer,
    deleted: &DeleteAnswer,
) -> BuilderPlan {
    let mut plan = BuilderPlan::for_every_engine();

    // The table takes its new name, then the indexes and keys named after
    // the former one take theirs.
    for rename in renamed.tables().iter().filter(|found| found.to == table) {
        plan.rename_table(&rename.from, table);
    }
    for rename in renamed
        .indexes()
        .iter()
        .filter(|found| found.table == table)
    {
        plan.rename_index(
            table,
            (&rename.from, rename.named_for.as_str()),
            (&rename.to, table),
        );
    }
    for rename in renamed.keys().iter().filter(|found| found.table == table) {
        let key = &rename.key;
        plan.rename_key(
            table,
            (key.old_table.as_str(), key.old_target.as_str()),
            (table, key.key.to_table.as_str()),
            &key.key,
            &key.target_at_run,
        );
    }
    for rename in renamed
        .columns()
        .iter()
        .filter(|found| found.table == table)
    {
        plan.rename_column(table, &rename.from, &rename.to);
    }

    // What is in the way of the columns goes first. A key of a renamed
    // table that goes still has the name it was given under the former
    // table name, and so does its index.
    for index in deleted
        .indexes()
        .iter()
        .filter(|found| found.table == table)
    {
        plan.delete_index(table, &index.named_for, &index.index, File::Migration);
    }
    for key in deleted.keys().iter().filter(|found| found.table == table) {
        plan.delete_key(
            table,
            fk_constraint_name(&key.named_for, &key.key.from_column, &key.key.to_table),
            &key.key,
            File::Migration,
        );
    }

    for (_, update) in &updated.0 {
        match update {
            // Becoming (or stopping being) an enum: `col_type` alone doesn't
            // capture this (an enum column keeps col_type "String"), so it
            // is a couple of its own, found before the type change below.
            Update::EnumColumn(found) if found.table == table => {
                plan.modify_enum_column(table, &found.from, &found.to);
            }
            // type change => manual
            Update::Column(found)
                if found.table == table && found.from.col_type != found.to.col_type =>
            {
                plan.modify_column_type(&found.to.name, found.from.col_type, found.to.col_type);
            }
            // nullable -> not_null included: written anyway, risky if NULLs exist.
            Update::Column(found) if found.table == table => {
                plan.modify_column(table, &found.from, &found.to);
            }
            // A column of another table.
            Update::EnumColumn(_) | Update::Column(_) => {}
        }
    }

    // What depends on the columns comes after them.
    for column in created
        .columns()
        .iter()
        .filter(|found| found.table == table)
    {
        plan.create_column(table, &column.column);
    }
    for key in created.keys().iter().filter(|found| found.table == table) {
        plan.create_key(
            table,
            fk_constraint_name(table, &key.key.from_column, &key.key.to_table),
            &key.key,
            File::Migration,
        );
    }
    for index in created
        .indexes()
        .iter()
        .filter(|found| found.table == table)
    {
        plan.create_index(table, table, &index.index, File::Migration);
    }

    // What destroys data closes the migration, so a failure before it
    // leaves nothing that can't be undone.
    for column in deleted
        .columns()
        .iter()
        .filter(|found| found.table == table)
    {
        plan.delete_column(table, &column.column);
    }

    plan
}
