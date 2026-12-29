//! The variant `create` of the data builder: what the finds found
//! (`CreateFound`), each couple with its place (`CreatePlaced`), once what
//! the variant refuses is passed (`CreateChecked`), handed to the
//! orchestrator (`CreateAnswer`).
mod apply;
mod collect_data;
mod created_couples;
mod treat;
pub(crate) mod validate;

pub use apply::CreateAnswer;
pub use collect_data::CreateFound;
pub use created_couples::Create;
use created_couples::{columns, enum_types, enum_values, extensions, indexes, keys, tables};
pub use treat::CreatePlaced;
pub use validate::CreateChecked;
