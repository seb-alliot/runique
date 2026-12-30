//! The variant `rename` of the data builder. It comes first: what a rename
//! names is neither created nor deleted, and the other variants receive
//! what it found. What the finds found (`RenameFound`), each couple with
//! its place (`RenamePlaced`), once what the variant refuses is passed
//! (`RenameChecked`), handed to the orchestrator (`RenameAnswer`).
mod apply;
mod collect_data;
mod renamed_couples;
mod treat;
pub(crate) mod validate;

pub use apply::RenameAnswer;
pub use collect_data::RenameFound;
pub use renamed_couples::Rename;
pub use treat::RenamePlaced;
pub use validate::RenameChecked;
