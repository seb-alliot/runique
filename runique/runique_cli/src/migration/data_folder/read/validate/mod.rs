//! Read 3: what the read refuses.
mod parallel;
mod unknown;
mod unreadable;

pub use parallel::{check_parallel, started_from};
pub(crate) use unreadable::{enums_of, located, validate_models};

pub(in crate::migration::data_folder::read) use parallel::ValidateParallel;
pub(in crate::migration::data_folder::read) use unknown::ValidateUnknown;
pub(in crate::migration::data_folder::read) use unreadable::ValidateUnreadable;
