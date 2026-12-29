//! The pages that change what an account may do: an admin's rights grid,
//! a change of rank. Each write goes through its gate operation.
pub(crate) mod grid;
pub mod rank;
pub mod rights;
pub mod transfer;
