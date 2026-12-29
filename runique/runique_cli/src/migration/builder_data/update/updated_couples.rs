//! What stays under its name and changes.
use crate::migration::{
    data::{column::update::UpdateColumn, enum_column::update::UpdateEnumColumn},
    utils::{Couple, picked},
};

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
pub(super) fn columns<'a>(couples: impl Iterator<Item = &'a Update>) -> Vec<UpdateColumn> {
    picked(couples, |update| match update {
        Update::Column(updated) => Some(updated),
        Update::EnumColumn(_) => None,
    })
}

/// The columns that enter an enum or leave it among `couples`.
pub(super) fn enum_columns<'a>(couples: impl Iterator<Item = &'a Update>) -> Vec<UpdateEnumColumn> {
    picked(couples, |update| match update {
        Update::EnumColumn(updated) => Some(updated),
        Update::Column(_) => None,
    })
}
