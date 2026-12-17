//! Update 3: what the variant refuses.
use anyhow::Result;

use super::{Update, treat::UpdatePlaced};
use crate::migration::data::{Order, primary_key};

/// The placed couples, once the variant has looked at them.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UpdateChecked {
    pub couples: Vec<(Order, Update)>,
}

impl UpdatePlaced {
    /// Refuses a run in which the primary key of a table changed: nothing
    /// migrates it yet. Nothing is refused of a column redefined.
    pub fn validate(self) -> Result<UpdateChecked> {
        primary_key::check(&self.primary_keys)?;
        Ok(UpdateChecked {
            couples: self.couples,
        })
    }
}
