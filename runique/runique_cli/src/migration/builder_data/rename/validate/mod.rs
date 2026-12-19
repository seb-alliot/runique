//! Rename 3: what the variant refuses.
pub(crate) mod name_too_long;

use anyhow::Result;

use super::{Rename, treat::RenamePlaced};
use crate::migration::{
    data::{Order, column, table},
    utils::refuse_long_names,
};

/// The placed couples, once what the variant refuses is passed.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RenameChecked(pub Vec<(Order, Rename)>);

impl RenamePlaced {
    /// Refuses two tables, or two columns, that both come from one, then a key or an index
    /// whose new name is too long for the database.
    pub fn validate(self) -> Result<RenameChecked> {
        table::rename::check(&super::tables(self.0.iter().map(|(_, couple)| couple)))?;
        column::rename::check(&super::columns(self.0.iter().map(|(_, couple)| couple)))?;
        refuse_long_names(&name_too_long::long_names(
            self.0.iter().map(|(_, couple)| couple),
        ))?;
        Ok(RenameChecked(self.0))
    }
}
