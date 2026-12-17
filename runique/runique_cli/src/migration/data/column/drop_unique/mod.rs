//! The uniqueness of a column taken away, on the engines that keep it apart
//! from the column.
mod execute;
mod mysql;
mod postgres;
mod write;

pub use execute::execute;
pub(crate) use write::write;

#[cfg(all(test, any(feature = "sqlite", feature = "postgres", feature = "mysql")))]
mod tests;
