use super::*;

mod diff;
mod extend_changes;
mod main_changes;
mod table_changes;

pub(crate) use diff::Diff;
use extend_changes::extend_changes;
use main_changes::main_changes;

use crate::migration::{
    builder_data::read::apply::compared::{compared_enums, compared_tables},
    data::primary_key,
};

impl BuilderOrchestrator<'_> {
    /// Takes the answers of the data builder: what the four variants found
    /// in the run, `rename` first, the others receiving what it found.
    /// Nothing is written.
    pub(in crate::migration::orchestrator) fn compare(mut self) -> Result<Self> {
        // Two tables that come from one, or a renamed key or index whose
        // name is too long, stop the run before anything else is compared.
        let renamed = RenameFound::collect(&self.state);
        let rename = renamed.clone().treat().validate()?.apply();
        // So does a primary key that changed.
        let changed_keys: Vec<String> = compared_tables(&self.state, &renamed.tables())
            .iter()
            .filter_map(|(previous, current)| primary_key::find(previous, current))
            .collect();
        primary_key::check(&changed_keys)?;
        let create = CreateFound::collect(&self.state, &renamed)
            .treat()
            .validate()?
            .apply();
        let update = UpdateFound::collect(&self.state, &renamed)
            .treat()
            .validate();
        self.unmigrated_types = update.unmigrated_types.clone();
        self.diff = Diff {
            create,
            update: update.apply(),
            delete: DeleteFound::collect(&self.state, &renamed)
                .treat()
                .validate()
                .apply(),
            rename,
        };

        // The files of the tables are still written from `Changes`: the
        // answers, put by table.
        self.main_changes = main_changes(&self.state, &self.diff);
        self.extend_planned = extend_changes(&self.state, &self.diff);
        // A table Runique migrated that no model produces any more.
        self.dropped = self
            .diff
            .delete
            .tables()
            .into_iter()
            .map(|deleted| deleted.table)
            .collect();

        let (enums_before, enums_declared) = compared_enums(&self.state);
        self.enums_declared = enums_declared
            .into_iter()
            .map(|declared| declared.name)
            .collect();

        self.upgrades = snapshot_upgrades(
            &self.state.extensions,
            &self.state.models,
            &self.main_changes,
            &self.extend_planned,
            self.migrations_path,
            &self.state.snapshots_without_lengths,
            &self.state.extension_snapshots_without_lengths,
        );
        self.upgrades.extend(enum_snapshot_upgrades(
            &enums_before,
            &self.state.enums,
            self.migrations_path,
        ));
        Ok(self)
    }
}
