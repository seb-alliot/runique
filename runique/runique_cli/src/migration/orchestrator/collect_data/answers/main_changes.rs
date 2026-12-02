use super::{Diff, table_changes::table_changes};
use crate::migration::{
    builder_data::diff::creation_of, builder_data::read::ReadState, types::Changes,
};

/// The `Changes` of every model that has something to migrate, in the order
/// of the models, from what the variants answered: a table Runique has not
/// migrated yet is created, the others take what was found in them.
pub(super) fn main_changes(state: &ReadState, diff: &Diff) -> Vec<Changes> {
    let created = diff.create.tables();
    state
        .models
        .iter()
        .map(|schema| {
            match created
                .iter()
                .any(|created| created.table.table_name == schema.table_name)
            {
                true => creation_of(schema),
                false => table_changes(&schema.table_name, diff),
            }
        })
        .filter(|changes| !changes.is_empty())
        .collect()
}
