use super::*;

mod new_key_to_later_table;

pub(crate) use new_key_to_later_table::new_key_to_later_table;

impl BuilderOrchestrator<'_> {
    /// One guard over the whole run, tables, extensions and drops together:
    /// a destructive change is refused unless forced.
    pub(in crate::migration::orchestrator) fn check(self) -> Result<Self> {
        let mut checked: Vec<Changes> = self.main_changes.clone();
        checked.extend(self.extend_planned.iter().map(|(_, c)| c.clone()));
        // A table Runique migrated that no model produces any more.
        let dropped: Vec<ParsedSchema> = self
            .diff
            .delete
            .tables()
            .into_iter()
            .map(|deleted| deleted.table)
            .collect();
        checked.extend(dropped_as_changes(&dropped));
        check_destructive(&checked, self.force)?;
        Ok(self)
    }

    /// Nothing is written unless everything holds: a key that is new to a
    /// renamed table and can't wait for its target stops the run.
    pub(in crate::migration::orchestrator) fn validate(self) -> Result<Self> {
        new_key_to_later_table(&self.renamed, &self.created, &self.diff.create.keys())?;
        Ok(self)
    }
}
