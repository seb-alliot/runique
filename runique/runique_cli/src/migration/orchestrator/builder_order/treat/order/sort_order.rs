use super::*;
use crate::migration::builder_data::read::apply::compared::compared_extensions;

/// What the sort puts in order: the tables renamed, created, and those
/// that stay and change, each in the order their migrations run; the
/// extended framework tables that change; the tables dropped.
#[derive(Clone, Debug, Default)]
pub(crate) struct SortOrder {
    pub(crate) renamed: Vec<RenameTable>,
    pub(crate) created: Vec<CreateTable>,
    pub(crate) existing: Vec<String>,
    pub(crate) extended: Vec<String>,
    pub(crate) dropped: Vec<DeleteTable>,
}

impl SortOrder {
    /// Puts the tables in the order their migrations run: the renamed ones
    /// by name, the new ones as their keys ask for (a referenced table is
    /// created before the one that references it), then those that stay and
    /// change, by name; the extended framework tables keep the order of
    /// their blocks; the dropped ones go from the one that references.
    pub(crate) fn of(state: &ReadState, diff: &Diff) -> Self {
        let renamed = renamed_order(diff.rename.tables());
        let created = creation_order(diff.create.tables(), |created| &created.table);
        let existing = existing_order(
            state
                .models
                .iter()
                .map(|schema| &schema.table_name)
                .filter(|table| {
                    !renamed.iter().any(|renamed| renamed.to == **table)
                        && !created
                            .iter()
                            .any(|created| created.table.table_name == **table)
                        && diff.touches(table)
                })
                .cloned()
                .collect(),
        );
        let extended = compared_extensions(state)
            .into_iter()
            .map(|(_, block)| block.table_name)
            .filter(|table| diff.touches(table))
            .collect();
        Self {
            renamed,
            created,
            existing,
            extended,
            dropped: drop_order(diff.delete.tables()),
        }
    }
}
