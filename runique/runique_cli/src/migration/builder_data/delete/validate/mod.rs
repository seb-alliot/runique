//! Delete 3: what the variant refuses.
mod sqlite_keys;

use anyhow::Result;

use super::{Delete, treat::DeletePlaced};
use crate::migration::{data::Order, types::KeySupport};

/// The placed couples, once what the variant refuses is passed.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DeleteChecked(pub Vec<(Order, Delete)>);

impl DeletePlaced {
    /// Refuses a key taken off a table that stays where the engine of the
    /// project (`keys`) can't do it in place. Nothing is refused of an enum
    /// here: a value taken out is the orchestrator's, once the question per
    /// table has set its tables aside.
    pub(crate) fn validate(self, keys: KeySupport) -> Result<DeleteChecked> {
        sqlite_keys::sqlite_keys(self.0.iter().map(|(_, couple)| couple), keys)?;
        Ok(DeleteChecked(self.0))
    }
}
