//! Create 4: the answer, handed to the orchestrator.
use super::{Create, validate::CreateChecked};
use crate::migration::data::Order;

/// Each couple with its place: what the orchestrator writes its files from.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CreateAnswer(pub Vec<(Order, Create)>);

impl CreateChecked {
    /// Hands the couples over.
    pub fn apply(self) -> CreateAnswer {
        CreateAnswer(self.0)
    }
}

impl CreateAnswer {
    /// The couples, without their place.
    pub(super) fn couples(&self) -> impl Iterator<Item = &Create> {
        self.0.iter().map(|(_, couple)| couple)
    }
}
