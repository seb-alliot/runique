//! A value an `up` added to an enum, taken out by its `down`: the rows that
//! hold it take the value the developer typed.
mod execute;
mod write;

pub use execute::execute;
pub(crate) use write::write;
