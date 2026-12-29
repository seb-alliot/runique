//! Read 3.2: two migrations written in parallel for the same thing.
mod check_parallel;
mod check_parallel_migrations;
mod started_from;

pub use check_parallel::check_parallel;
pub(in crate::migration::builder_data::read) use check_parallel_migrations::ValidateParallel;
pub use started_from::started_from;
