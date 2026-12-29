//! The variant `delete` of the data builder: what the finds found
//! (`DeleteFound`), each couple with its place (`DeletePlaced`), once what
//! the variant refuses is passed (`DeleteChecked`), handed to the
//! orchestrator (`DeleteAnswer`).
mod apply;
mod collect_data;
mod deleted_couples;
mod treat;
mod validate;

pub use apply::DeleteAnswer;
pub use collect_data::DeleteFound;
pub use deleted_couples::Delete;
use deleted_couples::{columns, enum_types, enum_values, indexes, keys, merged_values, tables};
pub use treat::DeletePlaced;
pub use validate::DeleteChecked;
