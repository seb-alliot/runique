use super::*;

mod new_key_to_later_table;

pub(crate) use new_key_to_later_table::new_key_to_later_table;

/// The files of a run, once everything holds: what is journalled.
pub(crate) struct Validated {
    pub(crate) migration: Migration,
}

impl Migration {
    /// Nothing is written unless everything holds: a key that is new to a
    /// renamed table and can't wait for its target stops the run.
    pub(in crate::migration::orchestrator) fn validate(self) -> Result<Validated> {
        let (order, diff) = (&self.sequenced.order, &self.sequenced.diff);
        new_key_to_later_table(&order.renamed, &order.created, &diff.create.keys())?;
        Ok(Validated { migration: self })
    }
}
