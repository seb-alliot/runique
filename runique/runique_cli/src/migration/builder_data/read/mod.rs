//! The read of the data builder: what the project declares (its models,
//! its `extend!{}` blocks), the status of its migrations and what it has
//! migrated (its snapshots), in four steps. It changes nothing: it says what
//! there is to act on.
pub(crate) mod apply;
pub(crate) mod collect_data;
mod read_state;
pub(crate) mod treat;
pub mod validate;

pub(crate) use read_state::{ReadState, read};
pub use validate::{check_parallel, started_from};
