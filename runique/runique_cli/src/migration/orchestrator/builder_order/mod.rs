//! The organizer of the modifications (`BuilderOrder`): it takes what the
//! data builder answered, puts every file and every change in the order
//! the database must receive them, asks the developer about what loses
//! data, works the plan out again after their choices and checks it can
//! run, then hands an execution plan to the build. Its four steps, each in
//! its folder: `collect_data`, `treat`, `validate`, `apply`.
mod apply;
mod collect_data;
mod order_run;
mod treat;
mod validate;

use super::*;
use crate::migration::utils::treat::destructive::treat::DestructiveItem;
pub(crate) use apply::ExecutionPlan;
use collect_data::CollectOrder;
pub(crate) use order_run::BuilderOrder;
#[cfg(test)]
pub(in crate::migration::orchestrator) use treat::Stage;
use treat::TreatOrder;
pub use treat::drop_order;
pub(crate) use treat::{FileChanges, RunFile};
#[cfg(test)]
pub(crate) use treat::{SortOrder, creation_order, from_point, run_files, run_order};
pub(crate) use validate::Followed;
use validate::ValidateOrder;
