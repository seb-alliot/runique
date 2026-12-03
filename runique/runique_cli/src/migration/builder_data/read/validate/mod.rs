//! Read 3: what the read refuses.
mod anomalies;
mod parallel;
mod unknown;
mod unreadable;
mod waiting;

pub use parallel::{check_parallel, started_from};
pub(crate) use unreadable::{enums_of, located, validate_files, validate_models};

pub(in crate::migration::builder_data::read) use parallel::ValidateParallel;
pub(in crate::migration::builder_data::read) use unknown::ValidateUnknown;
pub(in crate::migration::builder_data::read) use unreadable::ValidateUnreadable;
pub(in crate::migration::builder_data::read) use waiting::ValidateWaiting;
