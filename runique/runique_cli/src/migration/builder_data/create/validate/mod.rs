//! Create 3: what the variant refuses.
pub(crate) mod name_too_long;
mod sqlite_keys;

use super::{Create, treat::CreatePlaced};
use crate::migration::{data::Order, utils::refuse_long_names};
use anyhow::Result;

/// The placed couples, once what the variant refuses is passed.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CreateChecked(pub Vec<(Order, Create)>);

impl CreatePlaced {
    /// Refuses a key or an index created whose name is too long for the
    /// database. A key added to an existing table under SQLite is not
    /// refused here yet: it still is when the migration runs.
    pub fn validate(self) -> Result<CreateChecked> {
        refuse_long_names(&name_too_long::long_names(
            self.0.iter().map(|(_, couple)| couple),
        ))?;
        Ok(CreateChecked(self.0))
    }
}
