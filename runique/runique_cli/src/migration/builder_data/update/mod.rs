//! The variant `update` of the data builder: what the finds found
//! (`UpdateFound`), each couple with its place (`UpdatePlaced`), once what
//! the variant refuses is passed (`UpdateChecked`), handed to the
//! orchestrator (`UpdateAnswer`).
mod apply;
mod collect_data;
mod treat;
mod updated_couples;
pub(crate) mod validate;

pub use apply::UpdateAnswer;
pub use collect_data::UpdateFound;
pub use treat::UpdatePlaced;
pub use updated_couples::Update;
use updated_couples::{columns, enum_columns};
pub use validate::UpdateChecked;
