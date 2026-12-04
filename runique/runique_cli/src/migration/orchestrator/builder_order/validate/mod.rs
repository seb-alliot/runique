//! BuilderOrder 3: the order checked against the developer's choices: the
//! question per table, a table refused set aside and the order worked out
//! again without it, then what can't run with `up` refused.
use super::*;

mod destructive;
mod new_key_to_later_table;

pub(crate) use destructive::Followed;
use destructive::SortDestructive;
pub(crate) use new_key_to_later_table::new_key_to_later_table;

/// The order, once the developer chose and it holds.
pub(in crate::migration::orchestrator) struct ValidateOrder {
    pub(in crate::migration::orchestrator) diff: Diff,
    pub(in crate::migration::orchestrator) order: SortOrder,
    pub(in crate::migration::orchestrator) refused: Vec<String>,
    pub(in crate::migration::orchestrator) followed: Vec<Followed>,
}

impl TreatOrder {
    /// Asks about each table that loses data, sets aside the ones refused
    /// and those that depend on them, works the order out again, gives each
    /// renamed key the target it has when it runs, then refuses a key that
    /// is new to a renamed table and can't wait for its target.
    pub(in crate::migration::orchestrator) fn validate(
        self,
        builder: &BuilderOrder<'_>,
    ) -> Result<ValidateOrder> {
        let orchestrator = builder.orchestrator;
        let SortDestructive {
            mut diff,
            state,
            refused,
            followed,
        } = SortDestructive::of(
            self.diff,
            &self.state,
            orchestrator.force,
            orchestrator.console,
            orchestrator.key_support(),
        )?;
        let order = match refused.is_empty() {
            true => self.order,
            false => SortOrder::of(&state, &diff),
        };
        resolve_renamed_keys(&order.renamed, diff.rename.keys_mut());
        new_key_to_later_table(&order.renamed, &order.created, &diff.create.keys())?;
        Ok(ValidateOrder {
            diff,
            order,
            refused,
            followed,
        })
    }
}
