//! Read 4: the state read, handed over.
use super::{ReadState, validate::ValidateUnknown};

pub(in crate::migration::data_folder::read) struct ApplyRead {
    pub(in crate::migration::data_folder::read) state: ReadState,
}

impl ValidateUnknown {
    /// Hands what was read to the one that asked.
    pub(in crate::migration::data_folder::read) fn apply(self) -> ApplyRead {
        ApplyRead { state: self.state }
    }
}
