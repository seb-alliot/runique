//! `migration up`: applies the migrations still waiting, then finishes
//! the ones the database applied.
pub(crate) mod apply;
mod collect_data;
mod migrate_up;
mod treat;
mod validate;

pub(crate) use apply::report::ApplyReport;
pub(crate) use migrate_up::up;
