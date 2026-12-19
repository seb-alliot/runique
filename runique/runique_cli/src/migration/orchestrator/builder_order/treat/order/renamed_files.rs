use super::*;
use crate::migration::{
    builder_data::rename::Rename,
    data::{Order, table::rename::name_at},
};

/// The files of `steps`, the renames of the tables in the order they run:
/// each gives a table its name, and what is named after the table follows or
/// goes with it, so its names are free for the table that comes next. A
/// table that waits under a provisional name takes its indexes and its keys
/// along under provisional names too, then gives them their own.
pub(super) fn renamed_files(diff: &Diff, steps: &[RenameTable]) -> Vec<FileChanges> {
    steps
        .iter()
        .enumerate()
        .map(|(at, step)| {
            let (before, after) = (&steps[..at], &steps[at + 1..]);
            // The model, the names of the diff.
            let table = name_at(after, &step.to);
            let arrives = table == step.to;
            let leaves = !before.iter().any(|done| done.to == step.from);

            let mut rename = diff.rename.of_table(&table).named_after_it();
            for (number, index) in rename.indexes_mut().enumerate() {
                if !leaves {
                    index.from.name = format!("{}_idx_{number}", step.from);
                }
                if !arrives {
                    index.to.name = format!("{}_idx_{number}", step.to);
                }
            }
            for (number, key) in rename.keys_mut().enumerate() {
                if !leaves {
                    key.key.old_name = format!("{}_fkey_{number}", step.from);
                }
                if !arrives {
                    key.key.name = format!("{}_fkey_{number}", step.to);
                }
            }
            rename
                .0
                .push((Order::RenameTable, Rename::Table(step.clone())));
            let delete = match leaves {
                true => DeleteAnswer(of_table(&diff.delete.0, &table)).named_after_it(),
                false => DeleteAnswer::default(),
            };
            let (rename, delete) = pointing(rename, delete, &steps[..=at]);
            FileChanges::RenameTable {
                table: step.clone(),
                rename,
                delete,
            }
        })
        .collect()
}

/// `rename` and `delete`, what a file renames and deletes, each key pointing
/// to the name its target has once the tables are renamed as `done`.
pub(super) fn pointing(
    mut rename: RenameAnswer,
    mut delete: DeleteAnswer,
    done: &[RenameTable],
) -> (RenameAnswer, DeleteAnswer) {
    for key in rename.keys_mut() {
        key.key.target_at_run = name_at(done, &key.key.old_target);
    }
    for key in delete.keys_mut() {
        key.target_at_run = name_at(done, &key.key.to_table);
    }
    (rename, delete)
}
