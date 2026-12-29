//! The state read, handed over.
use super::super::{ReadState, validate::ValidateWaiting};

pub(in crate::migration::builder_data::read) struct ApplyRead {
    pub(in crate::migration::builder_data::read) state: ReadState,
}

impl ValidateWaiting {
    /// Hands what was read to the one that asked.
    pub(in crate::migration::builder_data::read) fn apply(self) -> ApplyRead {
        ApplyRead { state: self.state }
    }
}
