use super::*;

mod creation_order;
mod dependency_order;
mod drop_order;
mod existing_order;
mod renamed_order;
mod stage;
mod stages;

pub(crate) use creation_order::creation_order;
pub use drop_order::drop_order;
use existing_order::existing_order;
use renamed_order::renamed_order;
pub(in crate::migration::orchestrator) use stage::Stage;
pub(in crate::migration::orchestrator) use stages::Stages;

use crate::migration::builder_data::read::apply::compared::compared_extensions;

impl BuilderOrchestrator<'_> {
    /// Puts the tables in the order their migrations run: the renamed ones
    /// by name, the new ones as their keys ask for (a referenced table is
    /// created before the one that references it), then those that stay and
    /// change, by name; the extended framework tables keep the order of
    /// their blocks; the dropped ones go from the one that references. The
    /// order of the files among themselves is the one of their stage
    /// (`Stages`).
    pub(in crate::migration::orchestrator) fn order(mut self) -> Result<Self> {
        self.renamed = renamed_order(self.diff.rename.tables());
        self.created = creation_order(self.diff.create.tables(), |created| &created.table);
        self.existing = existing_order(
            self.state
                .models
                .iter()
                .map(|schema| &schema.table_name)
                .filter(|table| {
                    !self.renamed.iter().any(|renamed| renamed.to == **table)
                        && !self
                            .created
                            .iter()
                            .any(|created| created.table.table_name == **table)
                        && self.diff.touches(table)
                })
                .cloned()
                .collect(),
        );
        self.extended = compared_extensions(&self.state)
            .into_iter()
            .map(|(_, block)| block.table_name)
            .filter(|table| self.diff.touches(table))
            .collect();
        self.dropped = drop_order(self.diff.delete.tables());
        resolve_renamed_keys(&self.renamed, self.diff.rename.keys_mut());
        Ok(self)
    }
}
