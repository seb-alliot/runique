//! Update 3: what the variant warns of.
pub(crate) mod unmigrated_type;

use super::{Update, treat::UpdatePlaced};
use crate::migration::data::Order;

/// The placed couples, once the variant has looked at them, and the type
/// changes that are not migrated yet, one line each: a warning, shown once
/// the files are written.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UpdateChecked {
    pub couples: Vec<(Order, Update)>,
    pub unmigrated_types: Vec<String>,
}

impl UpdatePlaced {
    /// Nothing is refused of a column redefined: a type change that is not
    /// migrated yet is noted, as a warning.
    pub fn validate(self) -> UpdateChecked {
        UpdateChecked {
            unmigrated_types: unmigrated_type::unmigrated_types(
                self.0.iter().map(|(_, couple)| couple),
            ),
            couples: self.0,
        }
    }
}
