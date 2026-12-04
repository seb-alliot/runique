//! Update 3: what the variant refuses, and what it warns of.
pub(crate) mod unmigrated_type;

use anyhow::Result;

use super::{Update, treat::UpdatePlaced};
use crate::migration::data::{Order, primary_key};

/// The placed couples, once the variant has looked at them, and the type
/// changes that are not migrated yet, one line each: a warning, shown once
/// the files are written.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UpdateChecked {
    pub couples: Vec<(Order, Update)>,
    pub unmigrated_types: Vec<String>,
}

impl UpdatePlaced {
    /// Refuses a run in which the primary key of a table changed: nothing
    /// migrates it yet. Nothing is refused of a column redefined: a type
    /// change that is not migrated yet is noted, as a warning.
    pub fn validate(self) -> Result<UpdateChecked> {
        primary_key::check(&self.primary_keys)?;
        Ok(UpdateChecked {
            unmigrated_types: unmigrated_type::unmigrated_types(
                self.couples.iter().map(|(_, couple)| couple),
            ),
            couples: self.couples,
        })
    }
}
