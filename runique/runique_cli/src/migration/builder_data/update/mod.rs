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

/// What is redefined, by its type.
#[derive(Clone, Debug, PartialEq)]
pub enum Update {
    Column(UpdateColumn),
    EnumColumn(UpdateEnumColumn),
}

/// The columns among `couples`.
fn columns<'a>(couples: impl Iterator<Item = &'a Update>) -> Vec<UpdateColumn> {
    couples
        .filter_map(|update| match update {
            Update::Column(updated) => Some(updated.clone()),
            Update::EnumColumn(_) => None,
        })
        .collect()
}

/// The columns that enter an enum or leave it among `couples`.
fn enum_columns<'a>(couples: impl Iterator<Item = &'a Update>) -> Vec<UpdateEnumColumn> {
    couples
        .filter_map(|update| match update {
            Update::EnumColumn(updated) => Some(updated.clone()),
            Update::Column(_) => None,
        })
        .collect()
}
