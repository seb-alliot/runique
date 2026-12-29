//! BuilderOrder 2: the provisional plan: the changes put in order of
//! priority (the files of the enums before or after the tables, the tables
//! in the order of their keys), then the files of the run, their names and what each
//! starts from.
mod from_point;
mod order;
mod treat_order;

use super::*;
pub(crate) use from_point::{RunFile, from_point};
#[cfg(test)]
pub(in crate::migration::orchestrator) use order::Stage;
pub use order::drop_order;
pub(crate) use order::{FileChanges, SortOrder, run_files};
#[cfg(test)]
pub(crate) use order::{creation_order, run_order};
pub(in crate::migration::orchestrator) use treat_order::TreatOrder;
