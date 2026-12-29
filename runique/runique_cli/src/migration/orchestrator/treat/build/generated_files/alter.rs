//! The migration of a table that changes: the cases its change asks for.
use crate::migration::{
    builder_data::{
        create::CreateAnswer,
        delete::DeleteAnswer,
        rename::RenameAnswer,
        update::{Update, UpdateAnswer},
    },
    orchestrator::treat::build::{builder::BuilderPlan, instruction::File},
    utils::rename_steps,
};

/// The name a column waits under while another one takes its name. With its
/// space, no field of a model can have it.
const PROVISIONAL_COLUMN: &str = "provisional column";

/// True if `body` has a line that isn't blank or a `//` comment, i.e. it actually calls `manager`.
/// An enum value taken away only emits a `// WARNING` comment, which is non-empty text but no
/// real statement, so a plain `is_empty()` check picks `manager` and leaves it unused.
pub(in crate::migration::orchestrator::treat::build) fn body_has_code(body: &str) -> bool {
    body.lines()
        .any(|line| !line.trim().is_empty() && !line.trim_start().starts_with("//"))
}

/// The cases a change of the table `table` asks for, from the couples of
/// that table the four variants answered (each narrowed by `of_table`), in
/// any order: where each runs and its way back are the builder's to tell.
pub(in crate::migration::orchestrator::treat::build) fn alter_plan(
    table: &str,
    renamed: &RenameAnswer,
    created: &CreateAnswer,
    updated: &UpdateAnswer,
    deleted: &DeleteAnswer,
) -> BuilderPlan {
    let mut plan = BuilderPlan::for_every_engine();

    // The table takes its new name, then the indexes and keys named after
    // the former one take theirs.
    for rename in renamed.tables() {
        plan.rename_table(&rename.from, table);
    }
    for rename in renamed.indexes() {
        plan.rename_index(table, &rename.from, &rename.to);
    }
    for rename in renamed.keys() {
        let key = &rename.key;
        plan.rename_key(
            table,
            &key.old_name,
            &key.name,
            &key.key,
            &key.target_at_run,
        );
    }
    let columns: Vec<(String, String)> = renamed
        .columns()
        .into_iter()
        .map(|rename| (rename.from, rename.to))
        .collect();
    for (from, to) in rename_steps(&columns, || PROVISIONAL_COLUMN.to_string()) {
        plan.rename_column(table, &from, &to);
    }

    // What is in the way of the columns goes first. A key of a renamed
    // table that goes still has the name it was given under the former
    // table name.
    for index in deleted.indexes() {
        plan.delete_index(table, &index.index, File::Migration);
    }
    for key in deleted.keys() {
        plan.delete_key(
            table,
            key.key.name_in(&key.named_for),
            &key.key,
            &key.target_at_run,
            File::Migration,
        );
    }

    for (_, update) in &updated.0 {
        match update {
            // Becoming (or stopping being) an enum: `col_type` alone doesn't
            // capture this (an enum column keeps col_type "String"), so it
            // is a couple of its own.
            Update::EnumColumn(found) => {
                plan.modify_enum_column(table, &found.from, &found.to);
            }
            // A change of type and nullable -> not_null included: written
            // anyway, once the developer accepted what they may lose.
            Update::Column(found) => {
                plan.modify_column(table, &found.from, &found.to);
            }
        }
    }

    for extension in created.extensions() {
        plan.create_extension(&extension.name);
    }

    // What depends on the columns comes after them.
    for column in created.columns() {
        plan.create_column(table, &column.column);
    }
    for key in created.keys() {
        plan.create_key(table, key.key.name_in(table), &key.key, File::Migration);
    }
    for index in created.indexes() {
        plan.create_index(table, &index.index, File::Migration);
    }

    // What destroys data closes the migration, so a failure before it
    // leaves nothing that can't be undone.
    for column in deleted.columns() {
        plan.delete_column(table, &column.column);
    }

    plan
}
