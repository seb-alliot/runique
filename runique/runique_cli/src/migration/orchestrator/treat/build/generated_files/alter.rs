//! The migration of a table that changes: the cases its change asks for.
use crate::migration::{
    builder_data::{
        create::CreateAnswer,
        delete::DeleteAnswer,
        rename::RenameAnswer,
        update::{Update, UpdateAnswer},
    },
    orchestrator::treat::build::{
        builder::BuilderPlan,
        instruction::{Create, Delete, File, Modify, Rename},
    },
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
    let mut plan = BuilderPlan::new();

    // The table takes its new name, then the indexes and keys named after
    // the former one take theirs.
    for rename in renamed.tables() {
        plan.case(Rename::Table {
            from: rename.from,
            to: table.to_string(),
        });
    }
    for rename in renamed.indexes() {
        plan.case(Rename::Index {
            table: table.to_string(),
            from: rename.from,
            to: rename.to,
        });
    }
    for rename in renamed.keys() {
        let key = rename.key;
        plan.case(Rename::Key {
            table: table.to_string(),
            from: key.old_name,
            to: key.name,
            key: key.key,
            target: key.target_at_run,
        });
    }
    let columns: Vec<(String, String)> = renamed
        .columns()
        .into_iter()
        .map(|rename| (rename.from, rename.to))
        .collect();
    for (from, to) in rename_steps(&columns, || PROVISIONAL_COLUMN.to_string()) {
        plan.case(Rename::Column {
            table: table.to_string(),
            from,
            to,
        });
    }

    // What is in the way of the columns goes first. A key of a renamed
    // table that goes still has the name it was given under the former
    // table name.
    for index in deleted.indexes() {
        plan.case(Delete::Index {
            table: table.to_string(),
            index: index.index,
            file: File::Migration,
        });
    }
    for key in deleted.keys() {
        plan.case(Delete::Key {
            table: table.to_string(),
            name: key.key.name_in(&key.named_for),
            key: key.key,
            target: key.target_at_run,
            file: File::Migration,
        });
    }

    for (_, update) in &updated.0 {
        match update {
            // Becoming (or stopping being) an enum: `col_type` alone doesn't
            // capture this (an enum column keeps col_type "String"), so it
            // is a couple of its own.
            Update::EnumColumn(found) => {
                plan.case(Modify::EnumColumn {
                    table: table.to_string(),
                    from: found.from.clone(),
                    to: found.to.clone(),
                });
            }
            // A change of type and nullable -> not_null included: written
            // anyway, once the developer accepted what they may lose.
            Update::Column(found) => {
                plan.case(Modify::Column {
                    table: table.to_string(),
                    from: found.from.clone(),
                    to: found.to.clone(),
                });
            }
        }
    }

    for extension in created.extensions() {
        plan.case(Create::Extension {
            name: extension.name,
        });
    }

    // What depends on the columns comes after them.
    for column in created.columns() {
        plan.case(Create::Column {
            table: table.to_string(),
            column: column.column,
        });
    }
    for key in created.keys() {
        plan.case(Create::Key {
            table: table.to_string(),
            name: key.key.name_in(table),
            target: key.key.to_table.clone(),
            key: key.key,
            file: File::Migration,
        });
    }
    for index in created.indexes() {
        plan.case(Create::Index {
            table: table.to_string(),
            index: index.index,
            file: File::Migration,
        });
    }

    // What destroys data closes the migration, so a failure before it
    // leaves nothing that can't be undone.
    for column in deleted.columns() {
        plan.case(Delete::Column {
            table: table.to_string(),
            column: column.column,
        });
    }

    plan
}
