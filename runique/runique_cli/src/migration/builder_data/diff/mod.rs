//! Diff calculation between two [`ParsedSchema`]: what changed between the
//! snapshot of a table and its model. What each case finds is in `data`, by
//! type then by action (`find`); the functions here put them together.
mod creation_of;
mod extensions;
mod follow_renames;

pub use crate::migration::data::table::delete::find as dropped_tables;
pub use creation_of::creation_of;
pub use extensions::plan_extend_changes;
pub use follow_renames::follow_renames;

use crate::migration::{
    builder_data::{
        create::CreateFound, delete::DeleteFound, rename::RenameFound, update::UpdateFound,
    },
    types::{Changes, ParsedSchema, TableChange},
};

/// Calculates differences between two table schemas. The values of an enum
/// are not compared here: an enum is an object of its own, whatever the
/// number of columns that use it, and the variants find what changes in it
/// (`RenameFound`, `CreateFound`, `DeleteFound`).
pub fn diff_schemas(previous: &ParsedSchema, current: &ParsedSchema) -> Changes {
    let named_for = current.table_name.as_str();
    // A rename is found first: what it names is neither added nor dropped.
    // What is found is what the variants found, put here by table. The
    // snapshot is given in line with the renamed tables (`follow_renames`):
    // only its columns are still to rename.
    let renamed = RenameFound::collect_columns(previous, current);
    let created = CreateFound::collect_columns(previous, current, &renamed);
    let updated = UpdateFound::collect_columns(previous, current, &renamed);
    let deleted = DeleteFound::collect_columns(previous, current, &renamed);

    Changes {
        table_name: current.table_name.clone(),
        added_columns: created
            .columns()
            .into_iter()
            .map(|created| created.column)
            .collect(),
        dropped_columns: deleted
            .columns()
            .into_iter()
            .map(|deleted| deleted.column)
            .collect(),
        modified_columns: updated.modified(&current.table_name),
        renames: Default::default(),
        added_fks: CreateFound::collect_keys(previous, current, &renamed)
            .keys()
            .into_iter()
            .map(|created| created.key)
            .collect(),
        dropped_fks: DeleteFound::collect_keys(previous, current, &renamed, named_for)
            .keys()
            .into_iter()
            .map(|deleted| deleted.key)
            .collect(),
        added_indexes: CreateFound::collect_indexes(previous, current, &renamed)
            .indexes()
            .into_iter()
            .map(|created| created.index)
            .collect(),
        dropped_indexes: DeleteFound::collect_indexes(previous, current, &renamed, named_for)
            .indexes()
            .into_iter()
            .map(|deleted| deleted.index)
            .collect(),
        table: TableChange::Altered,
        renamed_columns: renamed
            .columns()
            .into_iter()
            .map(|rename| (rename.from, rename.to))
            .collect(),
    }
}
