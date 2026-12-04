//! Create 3: what the variant refuses.
pub(crate) mod name_too_long;
mod sqlite_keys;

use anyhow::Result;

use super::{Create, treat::CreatePlaced};
use crate::migration::{data::Order, types::KeySupport, utils::refuse_long_names};

/// The placed couples, once what the variant refuses is passed.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CreateChecked(pub Vec<(Order, Create)>);

impl CreatePlaced {
    /// Refuses a key or an index created whose name is too long for the
    /// database, then a key added to an existing table where the engine of
    /// the project (`keys`) can't do it in place.
    pub(crate) fn validate(self, keys: KeySupport) -> Result<CreateChecked> {
        refuse_long_names(&name_too_long::long_names(
            self.0.iter().map(|(_, couple)| couple),
        ))?;
        sqlite_keys::sqlite_keys(self.0.iter().map(|(_, couple)| couple), keys)?;
        Ok(CreateChecked(self.0))
    }
}
