//! Delete 4: the answer, handed to the orchestrator.
use super::{Delete, validate::DeleteChecked};
use crate::migration::data::{Order, enum_value::delete::DeleteEnumValue, key::delete::DeleteKey};
use crate::migration::utils::{couples_where, picked};

/// Each couple with its place: what the orchestrator writes its files from.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DeleteAnswer(pub Vec<(Order, Delete)>);

impl DeleteChecked {
    /// Hands the couples over.
    pub fn apply(self) -> DeleteAnswer {
        DeleteAnswer(self.0)
    }
}

impl DeleteAnswer {
    /// The couples, without their place.
    pub(super) fn couples(&self) -> impl Iterator<Item = &Delete> {
        self.0.iter().map(|(_, couple)| couple)
    }

    /// What goes with the former name of a renamed table: the indexes and
    /// the keys named after it.
    pub(crate) fn named_after_it(&self) -> Self {
        Self(couples_where(&self.0, |couple| {
            matches!(couple, Delete::Index(_) | Delete::Key(_))
        }))
    }

    /// What is deleted in a table beside what is named after it: its columns.
    pub(crate) fn beside_its_name(&self) -> Self {
        Self(couples_where(&self.0, |couple| {
            matches!(couple, Delete::Column(_))
        }))
    }

    /// The keys deleted, to give each where it points while its migration
    /// runs.
    pub(crate) fn keys_mut(&mut self) -> impl Iterator<Item = &mut DeleteKey> {
        self.0.iter_mut().filter_map(|(_, couple)| match couple {
            Delete::Key(deleted) => Some(deleted),
            Delete::Table(_)
            | Delete::Column(_)
            | Delete::Index(_)
            | Delete::EnumType(_)
            | Delete::EnumValue(_) => None,
        })
    }

    /// The values merged into another, whatever their enum.
    pub fn merged_values(&self) -> Vec<DeleteEnumValue> {
        picked(self.couples(), |delete| match delete {
            Delete::EnumValue(found) if found.change_to.is_some() => Some(found),
            Delete::EnumValue(_)
            | Delete::Table(_)
            | Delete::Column(_)
            | Delete::Key(_)
            | Delete::Index(_)
            | Delete::EnumType(_) => None,
        })
    }
}
