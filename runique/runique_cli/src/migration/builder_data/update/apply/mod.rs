//! Update 4: the answer, handed to the orchestrator.
use super::{Update, validate::UpdateChecked};
use crate::migration::data::Order;

/// Each couple with its place: what the orchestrator writes its files from.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UpdateAnswer(pub Vec<(Order, Update)>);

impl UpdateChecked {
    /// Hands the couples over.
    pub fn apply(self) -> UpdateAnswer {
        UpdateAnswer(self.couples)
    }
}

impl UpdateAnswer {
    /// The couples, without their place.
    pub(super) fn couples(&self) -> impl Iterator<Item = &Update> {
        self.0.iter().map(|(_, couple)| couple)
    }
}
