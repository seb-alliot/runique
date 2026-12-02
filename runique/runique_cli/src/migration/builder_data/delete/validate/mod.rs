//! Delete 3: what the variant refuses.
mod sqlite_keys;

use super::{Delete, treat::DeletePlaced};
use crate::migration::data::Order;

/// The placed couples, once what the variant refuses is passed.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DeleteChecked(pub Vec<(Order, Delete)>);

impl DeletePlaced {
    /// Nothing is refused of an enum: what the variant refuses (a key taken
    /// off an existing table under SQLite) is about tables, which don't
    /// come through here yet.
    pub fn validate(self) -> DeleteChecked {
        DeleteChecked(self.0)
    }
}
