//! Read 4: the state read, handed over; and what each variant compares in
//! it (`compared`).
pub(crate) mod compared;

use super::{ReadState, validate::ValidateUnknown};

pub(in crate::migration::builder_data::read) struct ApplyRead {
    pub(in crate::migration::builder_data::read) state: ReadState,
}

impl ValidateUnknown {
    /// Hands what was read to the one that asked.
    pub(in crate::migration::builder_data::read) fn apply(self) -> ApplyRead {
        ApplyRead { state: self.state }
    }
}
