//! Delete 3: what the variant refuses.

use anyhow::Result;

use super::{Delete, treat::DeletePlaced};
use crate::migration::data::Order;

/// The placed couples, once what the variant refuses is passed.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DeleteChecked(pub Vec<(Order, Delete)>);

impl DeletePlaced {
    /// Nothing is refused of an enum here: a value taken out is the orchestrator's, once the question per
    /// table has set its tables aside.
    pub(crate) fn validate(self) -> Result<DeleteChecked> {
        Ok(DeleteChecked(self.0))
    }
}
