use super::*;

impl BuilderOrchestrator<'_> {
    /// One guard over the whole run, tables, extensions and drops together:
    /// a destructive change is refused unless forced.
    pub(in crate::migration::orchestrator) fn check(self) -> Result<Self> {
        let mut checked: Vec<Changes> = self.main_changes.clone();
        checked.extend(self.extend_planned.iter().map(|(_, c)| c.clone()));
        checked.extend(dropped_as_changes(&self.dropped));
        check_destructive(&checked, self.force)?;
        Ok(self)
    }
}
