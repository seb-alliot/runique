//! The order checked: the destructive changes, the names, the indexes.
use super::{
    super::*, Followed, destructive::SortDestructive, index_support::index_support,
    key_targets::key_targets, not_indexed::not_indexed, postgres_only::postgres_only,
};

/// The plan, once the developer chose and it holds: the files of the run,
/// the tables set aside and those that followed them.
pub(in crate::migration::orchestrator) struct ValidateOrder {
    pub(in crate::migration::orchestrator) files: Vec<RunFile>,
    pub(in crate::migration::orchestrator) refused: Vec<String>,
    pub(in crate::migration::orchestrator) followed: Vec<Followed>,
}

impl TreatOrder {
    /// Asks about each table that loses data, in the order of the plan,
    /// sets aside the ones refused and those that depend on them, the plan
    /// worked out again each time, then refuses a key of several columns its
    /// target isn't ready for, and a column the engine of the project can't
    /// create or has no index for.
    pub(in crate::migration::orchestrator) fn validate(
        self,
        builder: &BuilderOrder<'_>,
    ) -> Result<ValidateOrder> {
        let orchestrator = builder.orchestrator;
        let SortDestructive {
            plan,
            refused,
            followed,
        } = SortDestructive::of(self, orchestrator.force, orchestrator.console)?;
        key_targets(&plan.state.snapshots, &plan.diff)?;
        let changed = plan.run_tables();
        let tables = plan
            .state
            .models
            .iter()
            .chain(&plan.state.extensions)
            .filter(|schema| changed.contains(&schema.table_name.as_str()));
        if let Some(engine) = orchestrator.engine() {
            postgres_only(tables.clone(), &engine)?;
            index_support(tables.clone(), &engine)?;
            not_indexed(tables, &engine)?;
        }
        Ok(ValidateOrder {
            files: plan.files,
            refused,
            followed,
        })
    }
}
