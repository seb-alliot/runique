//! The variant `update` of the data builder: what the finds found
//! (`UpdateFound`), each couple with its place (`UpdatePlaced`), once what
//! the variant refuses is passed (`UpdateChecked`), handed to the
//! orchestrator (`UpdateAnswer`).
mod apply;
mod collect_data;
mod treat;
pub(crate) mod validate;

pub use apply::UpdateAnswer;
pub use collect_data::UpdateFound;
pub use treat::UpdatePlaced;
pub use validate::UpdateChecked;

use crate::migration::data::{column::update::UpdateColumn, enum_column::update::UpdateEnumColumn};
use crate::migration::utils::{Couple, picked};

/// What is redefined, by its type.
#[derive(Clone, Debug, PartialEq)]
pub enum Update {
    Column(UpdateColumn),
    EnumColumn(UpdateEnumColumn),
}

impl Couple for Update {
    fn table(&self) -> Option<&str> {
        match self {
            Update::Column(found) => Some(&found.table),
            Update::EnumColumn(found) => Some(&found.table),
        }
    }
}

/// The columns among `couples`.
fn columns<'a>(couples: impl Iterator<Item = &'a Update>) -> Vec<UpdateColumn> {
    picked(couples, |update| match update {
        Update::Column(updated) => Some(updated),
        Update::EnumColumn(_) => None,
    })
}

/// The columns that enter an enum or leave it among `couples`.
fn enum_columns<'a>(couples: impl Iterator<Item = &'a Update>) -> Vec<UpdateEnumColumn> {
    picked(couples, |update| match update {
        Update::EnumColumn(updated) => Some(updated),
        Update::Column(_) => None,
    })
}
