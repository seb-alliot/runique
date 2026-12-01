//! A foreign key renamed, through Runique (`migration::runtime`).
mod execute;
mod write;

pub use execute::execute;
pub(crate) use write::write;
