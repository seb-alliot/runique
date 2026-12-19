//! The empty rows of a column that `migration down` makes required again,
//! given the value the developer typed.
mod execute;
mod write;

pub use execute::execute;
pub(crate) use write::write;
