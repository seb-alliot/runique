//! BuilderOrder 3: the plan checked against the developer's choices: the
//! question per table, a table refused set aside and the plan worked out
//! again without it, then what can't run with `up` refused.
use super::*;

mod destructive;
mod new_key_to_later_table;

pub(crate) use destructive::Followed;
use destructive::SortDestructive;
pub(crate) use new_key_to_later_table::new_key_to_later_table;

/// The plan, once the developer chose and it holds: the files of the run,
/// the tables set aside and those that followed them, the type changes not
/// migrated yet.
pub(in crate::migration::orchestrator) struct ValidateOrder {
    pub(in crate::migration::orchestrator) files: Vec<RunFile>,
    pub(in crate::migration::orchestrator) refused: Vec<String>,
    pub(in crate::migration::orchestrator) followed: Vec<Followed>,
    pub(in crate::migration::orchestrator) unmigrated_types: Vec<String>,
}

impl TreatOrder {
    /// Asks about each table that loses data, in the order of the plan,
    /// sets aside the ones refused and those that depend on them, the plan
    /// worked out again each time, then refuses a key that is new to a
    /// renamed table and can't wait for its target.
    pub(in crate::migration::orchestrator) fn validate(
        self,
        builder: &BuilderOrder<'_>,
    ) -> Result<ValidateOrder> {
        let orchestrator = builder.orchestrator;
        let SortDestructive {
            plan,
            refused,
            followed,
        } = SortDestructive::of(
            self,
            orchestrator.force,
            orchestrator.console,
            orchestrator.key_support(),
        )?;
        new_key_to_later_table(
            &plan.order.renamed,
            &plan.order.created,
            &plan.diff.create.keys(),
        )?;
        Ok(ValidateOrder {
            files: plan.files,
            refused,
            followed,
            unmigrated_types: plan.diff.unmigrated_types,
        })
    }
}
