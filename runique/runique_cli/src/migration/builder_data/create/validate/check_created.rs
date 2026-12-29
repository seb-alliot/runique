//! Every created thing, accepted as it is.
use anyhow::Result;

use super::{
    super::{Create, treat::CreatePlaced},
    name_too_long,
};
use crate::migration::{data::Order, utils::refuse_long_names};

/// The placed couples, once what the variant refuses is passed.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CreateChecked(pub Vec<(Order, Create)>);

impl CreatePlaced {
    /// Refuses a key or an index created whose name is too long for the
    /// database.
    pub(crate) fn validate(self) -> Result<CreateChecked> {
        refuse_long_names(&name_too_long::long_names(
            self.0.iter().map(|(_, couple)| couple),
        ))?;
        Ok(CreateChecked(self.0))
    }
}
