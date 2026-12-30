//! The renames, once they hold.
use anyhow::Result;

use super::{
    super::{Rename, treat::RenamePlaced},
    name_too_long,
};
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
        table::rename::check(&self.tables())?;
        column::rename::check(&self.columns())?;
        refuse_long_names(&name_too_long::long_names(self.couples()))?;
        Ok(RenameChecked(self.0))
    }
}
